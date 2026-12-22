//! Talking to the running service: list, status, sync, the lookups
//! (search, groups, expand, complete), quit. A service that does not answer is started when the contacts is on
//! with an account (as the daemon would); off, the note says why.

use std::time::Duration;

use anyhow::{Context, bail};
use spectra_contacts_core::model::ContactsInfo;
use spectra_contacts_core::protocol::{ClientMsg, ServerMsg};
use spectra_contacts_core::{config, launch, paths};
use spectra_rt::io::NextLine;
use spectra_rt::time::timeout;
use spectra_servicekit::link::Link;

use super::format::{format_list, format_status, off_note};

async fn connect() -> std::io::Result<Link> {
    let sock = super::socket().map_err(std::io::Error::other)?;
    let mut l = Link::connect(&sock).await?;
    l.send(&ClientMsg::Hello {
        client: "cli".into(),
    })
    .await
    .map_err(std::io::Error::other)?;
    Ok(l)
}

/// The next state the service sends.
async fn info(l: &mut Link) -> anyhow::Result<ContactsInfo> {
    l.until(|m| match m {
        ServerMsg::State { contacts } => Some(*contacts),
        _ => None,
    })
    .await
}

/// The running service, else one started now when the contacts is on with
/// an account; `Err(info)`: off (what the config says, for the note).
async fn link() -> anyhow::Result<Result<Link, ContactsInfo>> {
    if let Ok(l) = connect().await {
        return Ok(Ok(l));
    }
    let cfg = config::load(&config::source(&paths::env))?;
    if !cfg.enable || cfg.accounts.is_empty() {
        return Ok(Err(ContactsInfo {
            enable: cfg.enable,
            ..Default::default()
        }));
    }
    let bin = launch::service_binary(&paths::env, launch::own_dir().as_deref());
    let log = paths::state_dir(&paths::env)
        .context("HOME is unset")?
        .join("service.log");
    launch::start_service(&paths::env, &bin, &["serve"], &log)?;
    for _ in 0..50 {
        spectra_rt::time::sleep(Duration::from_millis(100)).await;
        if let Ok(l) = connect().await {
            return Ok(Ok(l));
        }
    }
    bail!("the service did not start (see service.log in the state dir)")
}

/// The state now, from the service or (off) the config.
async fn info_now() -> anyhow::Result<ContactsInfo> {
    match link().await? {
        Ok(mut l) => info(&mut l).await,
        Err(off) => Ok(off),
    }
}

pub async fn list() -> anyhow::Result<()> {
    print!("{}", format_list(&info_now().await?));
    Ok(())
}

pub async fn status() -> anyhow::Result<()> {
    print!("{}", format_status(&info_now().await?));
    Ok(())
}

/// A link with the state it started with; the off note as an error.
async fn on() -> anyhow::Result<(Link, ContactsInfo)> {
    match link().await? {
        Ok(mut l) => {
            let i = info(&mut l).await?;
            Ok((l, i))
        }
        Err(off) => bail!("{}", off_note(&off).unwrap_or("contacts is off")),
    }
}

fn marks(c: &ContactsInfo) -> Vec<(String, Option<u64>)> {
    c.accounts
        .iter()
        .map(|a| (a.status.clone(), a.last_sync))
        .collect()
}

/// Asks for a sync now and waits until every account has finished one.
pub async fn sync() -> anyhow::Result<()> {
    let (mut l, before) = on().await?;
    if let Some(n) = off_note(&before) {
        bail!("{n}");
    }
    l.send(&ClientMsg::Sync).await?;
    let start = marks(&before);
    let done = timeout(Duration::from_secs(120), async {
        let mut seen_syncing = false;
        loop {
            let c = info(&mut l).await?;
            seen_syncing |= c.accounts.iter().any(|a| a.status == "syncing");
            let busy = c.accounts.iter().any(|a| a.status == "syncing");
            if !busy && (seen_syncing || marks(&c) != start) {
                return anyhow::Ok(c);
            }
        }
    })
    .await
    .map_err(|_| anyhow::anyhow!("the sync did not finish within 2 minutes"))??;
    print!("{}", format_status(&done));
    Ok(())
}

/// Stops the service (held deletes go out first); waits for its `bye`.
pub async fn quit() -> anyhow::Result<()> {
    let Ok(mut l) = connect().await else {
        println!("no service runs");
        return Ok(());
    };
    l.send(&ClientMsg::Quit).await?;
    let wait = async {
        while let Ok(Some(line)) = l.lines.next_line().await {
            if matches!(serde_json::from_str(&line), Ok(ServerMsg::Bye)) {
                break;
            }
        }
    };
    let _ = timeout(Duration::from_secs(8), wait).await;
    Ok(())
}

/// Stops the running service (held deletes go out first), waits until it
/// is gone and starts a new one when the contacts is on with an account
/// (spectra-org/shell/tools/dev after a rebuild, 2026-11-22). Clients reconnect by
/// themselves; a `bye` they got holds only until this one answers.
pub async fn restart() -> anyhow::Result<()> {
    if connect().await.is_ok() {
        quit().await?;
        // A stopping service still accepts (and closes) for a moment.
        let gone = async {
            while connect().await.is_ok() {
                spectra_rt::time::sleep(Duration::from_millis(50)).await;
            }
        };
        if timeout(Duration::from_secs(8), gone).await.is_err() {
            bail!("the old service did not stop");
        }
    }
    match link().await? {
        Ok(_) => println!("contacts service restarted"),
        Err(off) => println!(
            "stopped; not started again: {}",
            off_note(&off).unwrap_or("contacts is off")
        ),
    }
    Ok(())
}

/// The accounts whose enabled contacts `id` matches, each with whether it is
/// shown now.
/// A lookup: sends `msg`, waits for its answer.
pub async fn ask<T>(msg: ClientMsg, pick: impl Fn(ServerMsg) -> Option<T>) -> anyhow::Result<T> {
    let (mut l, _) = on().await?;
    l.send(&msg).await?;
    timeout(Duration::from_secs(10), l.until(pick))
        .await
        .map_err(|_| anyhow::anyhow!("no answer within 10 s"))?
}
