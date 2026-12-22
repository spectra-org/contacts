//! `spectra-contacts app` (103): the contacts window is its own Quickshell
//! process, `qs -p <app dir>/contacts-app.qml` (shell in the
//! repo, share/spectra-contacts/shell in the package), asked over IPC
//! target `contactsapp` or started detached; the work is the kit's
//! (spectra-qsapp, as music). The app gets `SPECTRA_CONTACTS` (this binary)
//! to start the service when none answers.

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

/// Runs `app …`; the app's output goes to `contacts/app.log` in the state dir.
pub fn run(args: spectra_qsapp::Args) -> anyhow::Result<()> {
    let log = paths::state_dir(&paths::env)
        .context("HOME is unset; set XDG_STATE_HOME")?
        .join("app.log");
    spectra_qsapp::command(&SPEC, args, &log)
}
