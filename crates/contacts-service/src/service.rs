//! The service: the socket (`paths::socket`), its clients (the window,
//! Mail, the CLI) and the contacts loop (`run`), restarted when the config
//! or the accounts change. Stops by itself 10 s after the last client left.

mod clients;
mod feed;

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spectra_accounts::{shared, store};
use spectra_contacts_core::accounts as core_accounts;
use spectra_contacts_core::config::{self, Config, Source};
use spectra_contacts_core::protocol::{self, ServerMsg};
use spectra_rt::sync::{Mutex, mpsc, watch as wch};
use spectra_rt::time::Instant;

use crate::accounts;
use crate::hub::{Bus, Event};
use crate::run::{Data, Ops};
use clients::Control;
use feed::feed;

const IDLE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(500);

/// Binds the socket unless a live service answers on it.
pub async fn claim(
    sock: &std::path::Path,
) -> std::io::Result<Option<spectra_servicekit::socket::Bound>> {
    spectra_servicekit::socket::claim(sock, Duration::from_secs(3)).await
}

pub struct Opts {
    pub socket: PathBuf,
    pub deps: Box<dyn Fn() -> crate::Deps + Send>,
    pub source: Box<dyn Fn() -> Source + Send>,
    pub chooser: Arc<dyn crate::ports::Chooser>,
    /// How long a merge waits, so it can be undone.
    pub undo: Duration,
    /// The state dir (the store, the accounts).
    pub dir: PathBuf,
    pub shutdown: Pin<Box<dyn Future<Output = ()>>>,
}

fn load(src: &Source) -> Option<Config> {
    match config::load(src) {
        Ok(mut c) => {
            if !c.enable_set {
                c.enable = true;
            }
            Some(c)
        }
        Err(e) => {
            eprintln!("contacts: config: {e:#}");
            None
        }
    }
}

struct Loop {
    bus: Bus,
    data: Arc<Data>,
    ops: Ops,
}

impl Loop {
    fn start(&self, cfg: &Config, o: &Opts, sharing: bool) -> spectra_rt::JoinHandle<()> {
        let fut = crate::run::run(
            self.bus.clone(),
            cfg.clone(),
            (o.deps)(),
            o.dir.clone(),
            self.data.clone(),
            self.ops.clone(),
        );
        let bus = self.bus.clone();
        spectra_rt::spawn(async move {
            bus.publish(Event::Sharing(sharing));
            if let Err(e) = fut.await {
                eprintln!("contacts: {e:#}");
            }
        })
    }
}

pub async fn serve(mut o: Opts) -> anyhow::Result<()> {
    let Some(bound) = claim(&o.socket).await? else {
        eprintln!("contacts: one is already running ({})", o.socket.display());
        return Ok(());
    };
    eprintln!(
        "contacts: service {} on {}",
        std::process::id(),
        o.socket.display()
    );
    let bus = Bus::new();
    let info = feed(&bus);
    let (bye_tx, bye) = wch::channel(false);
    let (control, mut from) = mpsc::unbounded_channel();
    let (ops_tx, ops_rx) = mpsc::unbounded_channel();
    let lp = Loop {
        bus: bus.clone(),
        data: Arc::new(Data::default()),
        ops: Arc::new(Mutex::new(ops_rx)),
    };
    let mut src = (o.source)();
    let loaded = load(&src);
    if let Some(c) = &loaded {
        accounts::use_shared_if_none(&o.dir, c);
    }
    let mut cfg_ok = loaded.is_some();
    let mut raw = loaded.unwrap_or_default();
    let acc_file = core_accounts::file(&o.dir);
    let mut acc_watch = store::Watch::new(&acc_file);
    let shared_file = core_accounts::shared_file(&o.dir);
    let mut shared_watch = shared::Watch::new(&shared_file);
    let effective = |raw: &Config| {
        core_accounts::effective(
            raw,
            &store::load(&acc_file, "contacts"),
            &shared::load(&shared_file, "contacts"),
        )
    };
    let mut cfg = effective(&raw);
    let accts = {
        let d = (o.deps)();
        let changed = control.clone();
        accounts::spawn(
            accounts::Ctx {
                dir: o.dir.clone(),
                transport: d.transport,
                secrets: d.secrets,
                sleep: crate::login::rt_sleep(),
                bus: bus.clone(),
                changed: Box::new(move || {
                    let _ = changed.send(Control::Accounts);
                }),
            },
            raw.clone(),
            core_accounts::managed_by(&src),
        )
    };
    let me = spectra_contacts_core::launch::Build::running();
    let ctx = Arc::new(clients::Ctx {
        bus: bus.clone(),
        info,
        data: lp.data.clone(),
        chooser: o.chooser.clone(),
        ops: ops_tx,
        bye,
        control,
        accounts: accts.clone(),
        hello: protocol::line(&ServerMsg::Hello {
            version: protocol::VERSION,
            pid: std::process::id(),
            build: me.id,
            exe: me.exe,
            features: protocol::FEATURES.iter().map(|f| f.to_string()).collect(),
        }),
        undo: o.undo,
        clients: Default::default(),
        closing: Default::default(),
    });
    let server = spectra_rt::spawn(clients::serve(bound.listener.clone(), ctx.clone()));
    let mut watch = spectra_servicekit::watch::Watch::new(src.clone(), None);
    let mut sharing = false;
    let mut worker = lp.start(&cfg, &o, sharing);
    let mut alone_since: Option<Instant> = None;
    let mut quit = false;
    loop {
        spectra_rt::select! {
            m = from.recv() => match m {
                Some(Control::Host(s)) => {
                    sharing = s;
                    bus.publish(Event::Sharing(s));
                }
                Some(Control::Quit) => {
                    eprintln!("contacts: quit");
                    quit = true;
                    break;
                }
                Some(Control::Accounts) => {
                    acc_watch.mark();
                    shared_watch.mark();
                    cfg = effective(&raw);
                    worker.abort();
                    worker = lp.start(&cfg, &o, sharing);
                }
                None => break,
            },
            () = spectra_rt::time::sleep(TICK) => {
                let reloaded = match watch.tick((o.source)()) {
                    Some(new) => load(&new).map(|c| (new, c)),
                    None => None,
                };
                let mut restart = false;
                if let Some((new, c)) = reloaded {
                    src = new;
                    raw = c;
                    cfg_ok = true;
                    restart = true;
                    eprintln!("contacts: config reloaded");
                }
                if acc_watch.changed() {
                    restart = true;
                    eprintln!("contacts: accounts changed");
                }
                if shared_watch.changed() {
                    restart = true;
                    eprintln!("contacts: shared accounts changed");
                    if cfg_ok && accounts::use_shared_if_none(&o.dir, &raw).is_some() {
                        acc_watch.mark();
                    }
                }
                if restart {
                    cfg = effective(&raw);
                    accts.send(accounts::Msg::Reload { cfg: raw.clone(), managed_by: core_accounts::managed_by(&src) });
                    worker.abort();
                    worker = lp.start(&cfg, &o, sharing);
                }
                let alone = ctx.clients.load(Ordering::Relaxed) == 0;
                match (alone, alone_since) {
                    (false, _) => alone_since = None,
                    (true, None) => alone_since = Some(Instant::now()),
                    (true, Some(t)) if t.elapsed() >= IDLE => {
                        eprintln!("contacts: no client; stopping");
                        break;
                    }
                    _ => {}
                }
            },
            () = &mut o.shutdown => {
                eprintln!("contacts: stopping");
                break;
            },
        }
    }
    ctx.closing.store(true, Ordering::Relaxed);
    bye_tx.send_replace(quit);
    worker.abort();
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    server.abort();
    drop(bound);
    Ok(())
}

#[cfg(test)]
mod tests;
