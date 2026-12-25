//! `spectra-contacts` (090): see `cli::USAGE`.

use std::sync::Arc;

use spectra_contacts::cli::{self, Cmd};
use spectra_contacts::{secret, service, system_clock, system_transport};
use spectra_contacts_core::{config, paths};

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = cli::parse(args).and_then(|cmd| {
        spectra_rt::block_on(async move {
            match cmd {
                Cmd::Serve => serve().await,
                other => cli::run(other).await,
            }
        })
    });
    match r {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("spectra-contacts: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn serve() -> anyhow::Result<()> {
    let secrets: Arc<dyn spectra_contacts::SecretStore> = Arc::new(secret::keyring());
    let dir = paths::state_dir(&paths::env)
        .ok_or_else(|| anyhow::anyhow!("HOME is unset; set XDG_STATE_HOME"))?;
    service::serve(service::Opts {
        chooser: std::sync::Arc::new(spectra_contacts::adapters::portal::Portal),
        undo: std::time::Duration::from_secs(6),
        socket: cli::socket()?,
        deps: Box::new(move || spectra_contacts::Deps {
            transport: system_transport(),
            secrets: secrets.clone(),
            clock: system_clock(),
        }),
        source: Box::new(|| config::source(&paths::env)),
        dir,
        shutdown: spectra_servicekit::signal::shutdown()?,
    })
    .await
}
