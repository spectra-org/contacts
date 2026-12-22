//! Where the contacts app keeps things (see `spectra_servicekit::paths`).

use std::path::PathBuf;

use spectra_servicekit::App;
pub use spectra_servicekit::env::{Env, env};
pub use spectra_servicekit::paths::{config_dir, spectra_config};

pub const APP: App = App {
    name: "contacts",
    bin: "spectra-contacts",
    bin_env: "SPECTRA_CONTACTS",
    config_env: "SPECTRA_CONTACTS_CONFIG",
    unit: "spectra-contacts.service",
};

/// The service's socket; `None` without `XDG_RUNTIME_DIR` (and no `SPECTRA_SOCKET`).
pub fn socket(env: Env) -> Option<PathBuf> {
    APP.socket(env)
}

/// `$XDG_STATE_HOME/spectra/contacts` (or `~/.local/state/…`).
pub fn state_dir(env: Env) -> Option<PathBuf> {
    APP.state_dir(env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn names() {
        let e = |k: &str| -> Option<OsString> {
            match k {
                "SPECTRA_SOCKET" => Some("/tmp/x/s".into()),
                "HOME" => Some("/h".into()),
                _ => None,
            }
        };
        assert_eq!(socket(&e), Some("/tmp/x/s-contacts".into()));
        assert_eq!(
            state_dir(&e),
            Some("/h/.local/state/spectra/contacts".into())
        );
    }
}
