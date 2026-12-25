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

/// The window's title bar and buttons.
#[derive(
    Deserialize, Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq, Default,
)]
#[serde(rename_all = "snake_case")]
pub enum Decorations {
    /// The window's own minimize, maximize and close in its header on a
    /// floating desktop (KDE, GNOME) and nothing on a tiling one
    /// (Hyprland, sway, niri, river).
    #[default]
    Auto,
    /// Always the window's own buttons (no desktop title bar).
    App,
    /// The desktop's title bar.
    System,
    /// Neither (the header still moves the window, the edges resize).
    None,
}

impl Decorations {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::App => "app",
            Self::System => "system",
            Self::None => "none",
        }
    }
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
    /// Where a new contact goes when the one adding it names no book (Mail's
    /// Add to contacts): a book by name, id, `<account>/<id>` or address,
    /// like `hide_books`; empty or none writable: the first writable book
    /// of the first account.
    pub default_book: String,
    /// Suggest cards that look like one person (the window's Duplicates
    /// page); merging is always your press.
    pub duplicates: bool,
    /// What the window shows while a screen is shared.
    pub sharing: Sharing,
    /// The window's title bar and buttons (`auto`: its own buttons on a
    /// floating desktop, none on a tiling one).
    pub decorations: Decorations,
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
            default_book: String::new(),
            duplicates: true,
            sharing: Sharing::Initials,
            decorations: Decorations::Auto,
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
        if self.hide_books.iter().any(|h| names(h, &a.name, b)) {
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

/// Whether `h` names the book: its name (any case), id, `<account>/<id>`
/// or address.
fn names(h: &str, account: &str, b: BookRef) -> bool {
    let h = h.trim();
    !h.is_empty()
        && (h.eq_ignore_ascii_case(b.name)
            || h == b.id
            || h == format!("{account}/{}", b.id)
            || h.trim_end_matches('/') == b.url.trim_end_matches('/'))
}

/// A synced address book, for the default book.
#[derive(Clone, Copy, Debug)]
pub struct Synced<'a> {
    pub account: &'a str,
    pub book: BookRef<'a>,
    pub writable: bool,
}

impl Config {
    /// Where a new contact without a book goes (`<account>/<id>`): the
    /// writable book `default_book` names, else the first writable book of
    /// the first account (the config's order), else of any.
    pub fn book_for_new(&self, books: &[Synced]) -> Option<String> {
        let key = |b: &Synced| format!("{}/{}", b.account, b.book.id);
        let ok = || books.iter().filter(|b| b.writable);
        if let Some(b) = ok().find(|b| names(&self.default_book, b.account, b.book)) {
            return Some(key(b));
        }
        self.accounts
            .iter()
            .find_map(|a| ok().find(|b| b.account == a.name))
            .or_else(|| ok().next())
            .map(key)
    }
}
