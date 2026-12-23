//! The contacts config: contacts.toml's keys, or the `[contacts]` table of
//! Spectra's config.toml (`file` says which). Looks and behaviour only:
//! accounts the config declares are optional and locked in the app, their
//! secrets come from a file, a command or the keyring, never from here.

pub mod file;
mod validate;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub use file::{Source, load, source};
pub use validate::{check_url, valid_name};

/// The account type: CardDAV (Nextcloud is CardDAV with its own sign-in).
#[derive(
    Deserialize, Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq, Default,
)]
pub enum Kind {
    #[default]
    #[serde(rename = "carddav")]
    Carddav,
}

/// What the window shows while a screen is shared.
#[derive(
    Deserialize, Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq, Default,
)]
#[serde(rename_all = "snake_case")]
pub enum Sharing {
    /// Initials only: no names, addresses or numbers.
    #[default]
    Initials,
    /// Everything, as when not sharing.
    Shown,
}

/// One address book of an account, by its id (the last part of its path).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BookOverride {
    /// Sync and show it.
    pub enable: bool,
}

impl Default for BookOverride {
    fn default() -> Self {
        Self { enable: true }
    }
}

/// An account the config declares (optional; locked in the app).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Account {
    /// Its name: letters, digits, `.`, `_`, `-`.
    pub name: String,
    #[serde(default)]
    pub kind: Kind,
    /// The CardDAV address (Nextcloud: `https://cloud.example.org/remote.php/dav`).
    pub url: String,
    #[serde(default)]
    pub username: Option<String>,
    /// A file holding the password (its first line).
    #[serde(default)]
    pub password_file: Option<PathBuf>,
    /// A command printing the password.
    #[serde(default)]
    pub password_command: Option<String>,
    /// Address books by id: `enable = false` leaves one out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub books: BTreeMap<String, BookOverride>,
    /// The shared account it uses (resolved by `accounts::resolve`).
    #[serde(skip)]
    #[schemars(skip)]
    pub shared: Option<spectra_accounts::Shared>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Use the contacts app (on where it is installed unless set).
    pub enable: bool,
    /// Whether `enable` was in the file (read, never written).
    #[serde(skip)]
    #[schemars(skip)]
    pub enable_set: bool,
    /// Minutes between syncs (5-240).
    #[schemars(range(min = 5, max = 240))]
    pub refresh_min: u32,
    /// Nextcloud's "Recently contacted" address book (people you mailed,
    /// kept by Nextcloud): synced and shown when true.
    pub recently_contacted: bool,
    /// Nextcloud's system address book of the server's users ("Accounts",
    /// "Konten"): synced and shown when true.
    pub system_address_book: bool,
    /// Address books left out (not synced, not shown, not completed for
    /// Mail), any account: by name ("Work"), id (the last part of its
    /// address), `<account>/<id>` or address. An account's `books.<id>`
    /// `enable = true` brings one back.
    pub hide_books: Vec<String>,
    /// What the window shows while a screen is shared.
    pub sharing: Sharing,
    /// Accounts the config declares (optional): shown "managed by config".
    pub accounts: Vec<Account>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enable: false,
            enable_set: false,
            refresh_min: 15,
            recently_contacted: false,
            system_address_book: false,
            hide_books: Vec::new(),
            sharing: Sharing::Initials,
            accounts: Vec::new(),
        }
    }
}

/// An address book as the server lists it, for the show rules.
#[derive(Clone, Copy, Debug)]
pub struct BookRef<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub url: &'a str,
}

impl Config {
    /// Whether the account's book is synced and shown: the account's
    /// `books.<id>` first, then `hide_books`, then Nextcloud's two
    /// generated books follow `recently_contacted` and `system_address_book`.
    pub fn book_shown(&self, a: &Account, b: BookRef) -> bool {
        if let Some(o) = a.books.get(b.id) {
            return o.enable;
        }
        let key = format!("{}/{}", a.name, b.id);
        let url = b.url.trim_end_matches('/');
        let hidden = self.hide_books.iter().map(|h| h.trim()).any(|h| {
            !h.is_empty()
                && (h.eq_ignore_ascii_case(b.name)
                    || h == b.id
                    || h == key
                    || h.trim_end_matches('/') == url)
        });
        if hidden {
            return false;
        }
        if is_recently_contacted(b.id) {
            return self.recently_contacted;
        }
        if is_system_address_book(b.id) {
            return self.system_address_book;
        }
        true
    }
}

/// Nextcloud's system address book of people the user mailed.
pub fn is_recently_contacted(id: &str) -> bool {
    id.starts_with("z-app-generated--contactsinteraction")
}

/// Nextcloud's system address book of the server's users ("Accounts").
pub fn is_system_address_book(id: &str) -> bool {
    id.starts_with("z-server-generated--system")
}

#[cfg(test)]
mod tests;
