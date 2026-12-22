//! The accounts page's wire types: the add form, a connection test's
//! answer and the running sign-in (the accounts kit's view). Never a secret
//! in `state`; the form's password only on the way in.

use std::fmt;

use serde::{Deserialize, Serialize};

pub use spectra_accounts::wire::SignInView as ContactsSignIn;

/// What the add wizard (or Sign in again) sends. `kind`: `nextcloud`
/// (Login Flow v2 in the browser) or `carddav` (user and password).
/// `Debug` leaves out the password.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactsAccountForm {
    pub kind: String,
    pub name: String,
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
    /// Use this shared account (its name): no server, no sign-in.
    pub shared: Option<String>,
    /// A Nextcloud sign-in also becomes the shared account the other apps
    /// can use ("Let my other apps use this account").
    pub share: bool,
}

impl fmt::Debug for ContactsAccountForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContactsAccountForm")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("url", &self.url)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<hidden>"))
            .field("shared", &self.shared)
            .field("share", &self.share)
            .finish()
    }
}

/// A connection test (`state.contacts.check`): nothing is saved by it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactsCheck {
    /// The form's name or the account tested.
    pub account: String,
    /// `checking` or `done`.
    pub step: String,
    pub ok: bool,
    /// With `ok`: `unchecked` (no password given: only the server).
    pub warn: Option<String>,
    /// What answered ("Nextcloud 30.0.2", "CardDAV").
    pub server: Option<String>,
    pub latency_ms: Option<u64>,
    /// Without `ok`: a kit problem kind (`auth`, `tls`, `not_found`, …).
    pub problem: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_hides_its_password() {
        let f: ContactsAccountForm = serde_json::from_str(
            r#"{"kind":"carddav","name":"work","url":"https://x","username":"me","password":"pw"}"#,
        )
        .unwrap();
        assert_eq!(f.password.as_deref(), Some("pw"));
        let d = format!("{f:?}");
        assert!(!d.contains("pw\"") && d.contains("<hidden>"), "{d}");
    }
}
