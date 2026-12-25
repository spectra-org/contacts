//! The contacts loop: syncs every account on start, every `refresh_min`
//! and when asked, keeps the store, rebuilds the in-memory index the
//! clients read (`Data`) and runs the writes clients ask for, one at a time.
//! Restarted by the service when the config or the accounts change.

mod duplicates;
mod info;
mod ops;
mod photos;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use spectra_contacts_core::config::{Account, Config};
use spectra_contacts_core::model::{ContactsAccountInfo, Duplicate};
use spectra_rt::sync::broadcast::error::RecvError;
use spectra_rt::sync::{Mutex, mpsc};

use crate::adapters::carddav::CardDav;
use crate::adapters::merged::{self, Pairs};
use crate::adapters::photos::Photos;
use crate::adapters::sqlite::{BookRow, Db};
use crate::domain::Index;
use crate::http::{Auth, Transport};
use crate::hub::{Bus, Event};
use crate::ports::DavError;
use crate::secret::{PasswordError, SecretStore, password};
use crate::sync::SyncError;

pub use duplicates::checked;
pub use ops::{Op, Reply, Request};

pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

pub struct Deps {
    pub transport: Transport,
    pub secrets: Arc<dyn SecretStore>,
    pub clock: Clock,
}

pub fn system_clock() -> Clock {
    Arc::new(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    })
}

/// What clients read between syncs: the index and the `used` counts.
#[derive(Default)]
pub struct Data {
    pub index: RwLock<Arc<Index>>,
    pub used: RwLock<Arc<HashMap<String, u32>>>,
    pub duplicates: RwLock<Arc<Vec<Duplicate>>>,
}

impl Data {
    pub fn index(&self) -> Arc<Index> {
        self.index.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn duplicates(&self) -> Arc<Vec<Duplicate>> {
        self.duplicates
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn used(&self) -> Arc<HashMap<String, u32>> {
        self.used.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// The writes' queue: one receiver for every loop the service starts.
pub type Ops = Arc<Mutex<mpsc::UnboundedReceiver<Request>>>;

pub fn db_path(dir: &Path) -> PathBuf {
    dir.join("contacts.db")
}

pub(crate) struct Worker {
    pub bus: Bus,
    pub cfg: Config,
    pub deps: Deps,
    pub db: Db,
    pub data: Arc<Data>,
    pub sharing: bool,
    pub accounts: Vec<ContactsAccountInfo>,
    pub photos: Photos,
    /// Photo keys that are no image this app reads (not tried again).
    pub failed_photos: HashSet<String>,
    /// The books the config hides, per the last sync (listed, not synced).
    pub hidden: Vec<BookRow>,
    /// The state dir (the merge's originals, the "not the same" answers).
    pub dir: PathBuf,
    pub not_same: Pairs,
}

impl Worker {
    /// The account's server, signed in.
    pub fn remote(
        &self,
        a: &Account,
    ) -> impl std::future::Future<Output = Result<CardDav, PasswordError>> + Send + use<> {
        let (transport, secrets, a) = (
            self.deps.transport.clone(),
            self.deps.secrets.clone(),
            a.clone(),
        );
        async move { remote(transport, secrets, a).await }
    }
}

async fn remote(
    transport: Transport,
    secrets: Arc<dyn SecretStore>,
    a: Account,
) -> Result<CardDav, PasswordError> {
    {
        let pw = password(&a, &secrets).await?;
        let user = a.username.clone().unwrap_or_else(|| a.name.clone());
        Ok(CardDav {
            dav: spectra_dav::Dav::new(transport, Some(Auth { user, password: pw })),
            url: a.url.clone(),
        })
    }
}

impl Worker {
    pub fn reload(&mut self) {
        let mut entries = self.db.entries().unwrap_or_else(|e| {
            eprintln!("contacts: store: {e}");
            Vec::new()
        });
        self.attach_photos(&mut entries);
        let ix = Index::new(entries);
        let duplicates = self.suggestions(&ix);
        *self
            .data
            .duplicates
            .write()
            .unwrap_or_else(|e| e.into_inner()) = Arc::new(duplicates);
        *self.data.index.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(ix);
        let used = self.db.used().unwrap_or_default();
        *self.data.used.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(used);
        self.bus.publish(Event::DataChanged);
        self.publish();
    }

    async fn sync_all(&mut self) {
        let accts = self.cfg.accounts.clone();
        for a in &accts {
            self.status(&a.name, "syncing", None);
            let r = match self.remote(a).await {
                Ok(r) => {
                    let s = match crate::sync::sync_account(&r, &mut self.db, &self.cfg, a).await {
                        Ok(s) => crate::sync::sync_photos(
                            &r,
                            &mut self.db,
                            &self.photos,
                            a,
                            &mut self.failed_photos,
                        )
                        .await
                        .map(|_| s),
                        Err(e) => Err(e),
                    };
                    s.map_err(|e| (e.kind(), matches!(e, SyncError::Dav(DavError::Net(_)))))
                }
                Err(PasswordError::Missing) => Err(("no_password", false)),
                Err(e) => Err((e.kind(), false)),
            };
            match r {
                Ok(s) => {
                    eprintln!(
                        "contacts: {}: synced {} address books, {} hidden",
                        a.name,
                        s.keep.len(),
                        s.hidden.len()
                    );
                    self.hidden.retain(|b| b.account != a.name);
                    self.hidden.extend(s.hidden);
                    let now = (self.deps.clock)();
                    if let Some(x) = self.accounts.iter_mut().find(|x| x.name == a.name) {
                        x.last_sync = Some(now);
                    }
                    self.status(&a.name, "ok", None);
                }
                Err((k, offline)) => {
                    eprintln!("contacts: {}: sync failed: {k}", a.name);
                    let st = if offline { "offline" } else { "error" };
                    self.status(&a.name, st, Some(k));
                }
            }
        }
        let names: Vec<&str> = accts.iter().map(|a| a.name.as_str()).collect();
        self.hidden.retain(|b| names.contains(&b.account.as_str()));
        if let Ok(books) = self.db.books() {
            for b in books
                .iter()
                .filter(|b| !names.contains(&b.account.as_str()))
            {
                let _ = self.db.remove_book(&b.key);
            }
        }
        self.reload();
    }

    fn status(&mut self, name: &str, status: &str, error: Option<&str>) {
        if let Some(x) = self.accounts.iter_mut().find(|x| x.name == name) {
            x.status = status.into();
            x.error = error.map(str::to_string);
        }
        self.publish();
    }
}

pub async fn run(
    bus: Bus,
    cfg: Config,
    deps: Deps,
    dir: PathBuf,
    data: Arc<Data>,
    ops: Ops,
) -> anyhow::Result<()> {
    let mut rx = bus.subscribe();
    let db = Db::open(&db_path(&dir))?;
    let accounts = cfg
        .accounts
        .iter()
        .map(|a| ContactsAccountInfo {
            name: a.name.clone(),
            status: if cfg.enable { "never" } else { "off" }.into(),
            ..Default::default()
        })
        .collect();
    let mut w = Worker {
        bus,
        cfg,
        deps,
        db,
        data,
        sharing: false,
        accounts,
        photos: Photos::new(dir.join("photos")),
        failed_photos: HashSet::new(),
        hidden: Vec::new(),
        not_same: merged::dismissed(&dir),
        dir,
    };
    w.reload();
    if !w.cfg.enable {
        std::future::pending::<()>().await;
    }
    let mut ops = ops.lock().await;
    let refresh = Duration::from_secs(u64::from(w.cfg.refresh_min) * 60);
    let mut sync_now = true;
    loop {
        if sync_now {
            w.sync_all().await;
            sync_now = false;
        }
        spectra_rt::select! {
            () = spectra_rt::time::sleep(refresh) => sync_now = true,
            e = rx.recv() => match e {
                Ok(Event::ContactsSync) => sync_now = true,
                Ok(Event::Sharing(s)) => {
                    w.sharing = s;
                    w.publish();
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return Ok(()),
            },
            r = ops.recv() => match r {
                Some(r) => w.handle(r).await,
                None => return Ok(()),
            },
        }
    }
}
