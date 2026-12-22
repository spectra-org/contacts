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
            sharing: Sharing::Initials,
            accounts: Vec::new(),
        }
    }
}

impl Account {
    /// Whether the address book `id` is synced: the config's override,
    /// else on (Nextcloud's "Recently contacted" follows `recently`).
    pub fn book_on(&self, id: &str, recently: bool) -> bool {
        match self.books.get(id) {
            Some(o) => o.enable,
            None => recently || !is_recently_contacted(id),
        }
    }
}

/// Nextcloud's system address book of people the user mailed.
pub fn is_recently_contacted(id: &str) -> bool {
    id.starts_with("z-app-generated--contactsinteraction")
}

#[cfg(test)]
mod tests;
