//! Contacts and groups as clients get them, and what they send to change
//! them. Ids: a contact `<account>/<book>/<file>`, a group by its form
//! (`cat:<account>/<book>:<name>`, or a group card's contact id).

use serde::{Deserialize, Serialize};

/// An address, number or postal address with its kinds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Labeled {
    pub value: String,
    /// `home`, `work`, `cell`, … (lower case; `pref` not among them).
    pub kinds: Vec<String>,
    pub pref: bool,
}

/// A row of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactRow {
    pub id: String,
    pub name: String,
    /// The preferred address; empty: none.
    pub email: String,
    /// With no address: the first number (the list's second line).
    pub phone: String,
    /// `<account>/<book>`.
    pub book: String,
    pub org: String,
    /// The photo's thumbnail (a local file the service keeps); empty: none.
    pub photo: String,
}

/// One contact, whole.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub id: String,
    pub book: String,
    pub uid: String,
    pub name: String,
    pub given: String,
    pub family: String,
    pub org: String,
    pub title: String,
    pub emails: Vec<Labeled>,
    pub phones: Vec<Labeled>,
    pub addresses: Vec<Labeled>,
    /// `YYYY-MM-DD` or `--MM-DD`.
    pub birthday: String,
    pub note: String,
    /// The groups it is in (ids).
    pub groups: Vec<String>,
    pub writable: bool,
    /// The photo's thumbnail (a local file); empty: none.
    pub photo: String,
}

/// What an edit sends (a new contact: no id). Fields not here (photo,
/// unknown properties) stay as they are on the server.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactInput {
    pub given: String,
    pub family: String,
    pub org: String,
    pub title: String,
    pub emails: Vec<Labeled>,
    pub phones: Vec<Labeled>,
    pub addresses: Vec<Labeled>,
    pub birthday: String,
    pub note: String,
}

/// A group, whatever the server stores.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub book: String,
    /// `categories` (Nextcloud), `kind` (vCard 4 group card) or `apple`
    /// (X-ADDRESSBOOKSERVER-KIND).
    pub source: String,
    /// Member contact ids.
    pub members: Vec<String>,
    /// Members with an email address.
    pub with_email: u32,
    pub writable: bool,
}

/// A completion: a group or a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Completion {
    Group {
        id: String,
        name: String,
        book: String,
        members: u32,
        with_email: u32,
    },
    Contact {
        id: String,
        name: String,
        email: String,
        book: String,
        /// The photo's thumbnail (a local file); absent: none.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        photo: String,
    },
}

/// An address to send to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Address {
    pub id: String,
    pub name: String,
    pub email: String,
}

/// A member left out of an expansion.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skipped {
    pub id: String,
    pub name: String,
    /// `no_email`.
    pub reason: String,
}

/// A group expanded to addresses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Expanded {
    pub group: String,
    pub name: String,
    pub addresses: Vec<Address>,
    pub skipped: Vec<Skipped>,
}

/// A `lookup` answer: an address that belongs to a contact (C3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Found {
    /// As asked, lower case.
    pub address: String,
    pub id: String,
    pub name: String,
    /// The organisation; empty: none.
    pub company: String,
    /// The photo's thumbnail (a local file); empty: none.
    pub photo: String,
    /// `<account>/<book>`.
    pub book: String,
    /// Whether its book can be written (an address can be added).
    pub writable: bool,
}
