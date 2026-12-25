//! `state.contacts`: what every client sees on connect and on change. No
//! name, address or number: those come only as answers to a request.

use serde::{Deserialize, Serialize};

/// One address book of an account.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookInfo {
    /// `<account>/<id>`.
    pub key: String,
    pub account: String,
    pub id: String,
    pub name: String,
    pub contacts: u32,
    pub groups: u32,
    pub writable: bool,
    /// Synced and shown; false: hidden by the config (`hide_books`,
    /// `[accounts.books]`, Nextcloud's generated books), listed only.
    pub enabled: bool,
}

/// One account as the window and the accounts page show it (the kit's
/// `AccountView` keys plus the sync's).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactsAccountInfo {
    pub name: String,
    /// `never`, `syncing`, `ok`, `offline`, `error` or `off`.
    pub status: String,
    /// With `error`: a kind (`auth`, `no_address_books`, `no_password`, …).
    pub error: Option<String>,
    pub kind: String,
    pub url: String,
    pub host: String,
    pub source: String,
    pub locked: Vec<String>,
    pub managed_by: String,
    pub adopted: bool,
    pub login: String,
    pub auth: String,
    pub shared: String,
    pub last_sync: Option<u64>,
    pub books: Vec<BookInfo>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactsInfo {
    pub enable: bool,
    /// A screen is shared (a host said so).
    pub sharing: bool,
    /// `none`, or `initials` while sharing: the window shows initials only.
    pub private: String,
    /// `[contacts] decorations`: auto | app | system | none.
    pub decorations: String,
    pub accounts: Vec<ContactsAccountInfo>,
    /// Every contact and group, all accounts (counts only).
    pub contacts: u32,
    pub groups: u32,
    /// Suggested merges (C6).
    #[serde(default)]
    pub duplicates: u32,
    /// The accounts page's running sign-in and last test.
    pub signin: Option<super::ContactsSignIn>,
    pub check: Option<super::ContactsCheck>,
}
