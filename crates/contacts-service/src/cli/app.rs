//! `spectra-contacts app` (103): the contacts window is its own Quickshell
//! process, `qs -p <app dir>/contacts-app.qml` (shell in the
//! repo, share/spectra-contacts/shell in the package), asked over IPC
//! target `contactsapp` or started detached; the work is the kit's
//! (spectra-qsapp, as music). The app gets `SPECTRA_CONTACTS` (this binary)
//! to start the service when none answers. `--contact <id>` (C3, Mail's
//! Open in Contacts) asks the window's `show(id)`, starting it first when
//! none runs.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::Context;
use spectra_contacts_core::paths;

pub const SPEC: spectra_qsapp::Spec = spectra_qsapp::Spec {
    name: "contacts app",
    entry: "contacts-app.qml",
    target: "contactsapp",
    shell_id: "spectra-contacts",
    shell_dir_env: "SPECTRA_CONTACTS_SHELL_DIR",
    beside: &["../share/spectra-contacts/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_CONTACTS",
};

/// How long a window just started has to answer `show`.
const STARTING: Duration = Duration::from_secs(8);

/// Runs `app …`; the app's output goes to `contacts/app.log` in the state dir.
pub fn run(args: spectra_qsapp::Args, contact: Option<String>) -> anyhow::Result<()> {
    let log = paths::state_dir(&paths::env)
        .context("HOME is unset; set XDG_STATE_HOME")?
        .join("app.log");
    let Some(id) = contact else {
        return spectra_qsapp::command(&SPEC, args, &log);
    };
    let dir = args.shell_dir.clone().unwrap_or_else(|| SPEC.default_dir());
    let entry = SPEC.entry(&dir);
    let entry = std::fs::canonicalize(&entry).unwrap_or(entry);
    let qs = spectra_qsapp::qs::qs_for(args.qs.clone(), &entry);
    let show = || {
        Command::new(&qs)
            .arg("ipc")
            .arg("-p")
            .arg(&entry)
            .args(["call", SPEC.target, "show", &id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    if show() {
        return Ok(());
    }
    spectra_qsapp::command(
        &SPEC,
        spectra_qsapp::Args {
            verb: spectra_qsapp::Verb::Open,
            ..args
        },
        &log,
    )?;
    let since = Instant::now();
    while since.elapsed() < STARTING {
        std::thread::sleep(Duration::from_millis(250));
        if show() {
            return Ok(());
        }
    }
    anyhow::bail!("the contacts window did not answer; it shows the list")
}
