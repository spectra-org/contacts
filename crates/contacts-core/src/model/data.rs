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
    /// A postal address's parts (`ADR`): PO box, extension, street, city,
    /// region, postal code, country; empty for anything else.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
    /// Which of the card's lines it is (as read); an edit sends it back, so
    /// that line keeps what the app doesn't show. None: a new one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<u32>,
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
    pub prefix: String,
    pub middle: String,
    pub suffix: String,
    pub nickname: String,
    pub org: String,
    pub department: String,
    pub title: String,
    pub role: String,
    pub emails: Vec<Labeled>,
    pub phones: Vec<Labeled>,
    pub addresses: Vec<Labeled>,
    /// `YYYY-MM-DD` or `--MM-DD`.
    pub urls: Vec<Labeled>,
    /// Chat addresses (`IMPP`).
    pub impps: Vec<Labeled>,
    /// Related people by name (links to other cards are not listed).
    pub related: Vec<Labeled>,
    pub birthday: String,
    pub anniversary: String,
    pub note: String,
    /// The card's version on the server, sent back with an edit.
    pub etag: Option<String>,
    /// The groups it is in (ids).
    pub groups: Vec<String>,
    pub writable: bool,
    /// The photo's thumbnail (a local file); empty: none.
    pub photo: String,
    /// Whether the card holds a picture at all (also one not shown here).
    pub has_photo: bool,
}

/// What an edit sends (a new contact: no id). A line the edit leaves as
/// it was stays byte for byte, and so does everything not here (unknown
/// properties). An `Option` left out is not touched.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactInput {
    pub given: String,
    pub family: String,
    pub prefix: Option<String>,
    pub middle: Option<String>,
    pub suffix: Option<String>,
    pub nickname: Option<String>,
    pub org: String,
    pub department: Option<String>,
    pub title: String,
    pub role: Option<String>,
    pub emails: Vec<Labeled>,
    pub phones: Vec<Labeled>,
    pub addresses: Vec<Labeled>,
    pub urls: Option<Vec<Labeled>>,
    pub impps: Option<Vec<Labeled>>,
    pub related: Option<Vec<Labeled>>,
    pub birthday: String,
    pub anniversary: Option<String>,
    pub note: String,
    /// The version the edit started from; another one now is a `conflict`.
    pub etag: Option<String>,
    /// The picture: absent, left as it is; empty, removed; else the picked
    /// file's path (the service crops and shrinks it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_file: Option<String>,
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
