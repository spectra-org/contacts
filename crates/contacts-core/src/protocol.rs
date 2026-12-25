//! The service protocol: line JSON over the service's Unix socket
//! (`paths::socket`), every message an object with a `type`. Version 1;
//! see docs/protocol.md. Answers carry the request's `req` and go to the
//! asker only.

use serde::{Deserialize, Serialize};

use crate::model::{
    Completion, Contact, ContactInput, ContactRow, ContactsAccountForm, ContactsInfo, Duplicate,
    Expanded, Found, Group, MergeChoices, MergePreview,
};

/// Bumped on any change a peer of another version could misread.
pub const VERSION: u32 = 1;

/// What this service answers beyond version 1's first set (C3), in its
/// `hello`: a client asks only for what is listed, so an older service is
/// "not offered", never an error.
pub const FEATURES: &[&str] = &[
    "lookup",
    "add_address",
    "remove_address",
    "default_book",
    "duplicates",
];

/// At most this many addresses in one `lookup`.
pub const LOOKUP_MAX: usize = 200;

/// Client → service.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
// One `save` is one message; boxing it would only move the bytes.
#[allow(clippy::large_enum_variant)]
pub enum ClientMsg {
    /// Optional; `client` names it in the log ("window", "mail", "cli").
    Hello {
        #[serde(default)]
        client: String,
    },
    /// From a host (Spectra's daemon): a screen is shared.
    Host { sharing: bool },
    /// The list: every contact, or one address book's (`book`) or group's
    /// members (`group`), filtered by `query`; reply `contacts`.
    List {
        #[serde(default)]
        req: String,
        #[serde(default)]
        book: Option<String>,
        #[serde(default)]
        group: Option<String>,
        #[serde(default)]
        query: String,
    },
    /// One contact; reply `contact`.
    Get {
        #[serde(default)]
        req: String,
        id: String,
    },
    /// Every group; reply `groups`.
    Groups {
        #[serde(default)]
        req: String,
    },
    /// Address completion: groups first, then people with an address,
    /// ranked by use; reply `completions`. `limit` default 8, at most 50.
    Complete {
        #[serde(default)]
        req: String,
        query: String,
        #[serde(default)]
        limit: Option<usize>,
    },
    /// A group to addresses (each member's preferred one); members without
    /// one come back in `skipped`; reply `expanded`.
    Expand {
        #[serde(default)]
        req: String,
        group: String,
    },
    /// Which of these addresses belong to a contact (at most `LOOKUP_MAX`,
    /// any case); reply `found` with the known ones only.
    Lookup {
        #[serde(default)]
        req: String,
        addresses: Vec<String>,
    },
    /// One more address for a contact (nothing written when it has it);
    /// reply `saved`.
    AddAddress {
        #[serde(default)]
        req: String,
        id: String,
        address: String,
    },
    /// An address off a contact (Mail's Undo of `add_address`); reply `saved`.
    RemoveAddress {
        #[serde(default)]
        req: String,
        id: String,
        address: String,
    },
    /// Addresses just sent to (Mail): ranks completion, nothing else kept.
    Used { addresses: Vec<String> },
    /// Save a contact (`id`: an existing one, else a new one in `book`, or
    /// with no `book` in the default one: `default_book`, else the first
    /// writable book of the first account);
    /// reply `saved`.
    Save {
        #[serde(default)]
        req: String,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        book: Option<String>,
        contact: ContactInput,
    },
    /// Delete a contact; reply `saved`.
    Delete {
        #[serde(default)]
        req: String,
        id: String,
    },
    /// Create a group (`id` none, in `book`) or rename one; `members` the
    /// contact ids it should hold; reply `saved`.
    SaveGroup {
        #[serde(default)]
        req: String,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        book: Option<String>,
        name: String,
        members: Vec<String>,
    },
    /// Delete a group (its members stay); reply `saved`.
    DeleteGroup {
        #[serde(default)]
        req: String,
        id: String,
    },
    /// Cards that look like one person (C6); reply `duplicates`.
    Duplicates {
        #[serde(default)]
        req: String,
    },
    /// What merging these would give; reply `merge_preview`.
    MergePreview {
        #[serde(default)]
        req: String,
        ids: Vec<String>,
    },
    /// Merge them, after the undo window: reply `saved` once written (or
    /// refused at once). `etags` as previewed: a card changed since is a
    /// `conflict`.
    Merge {
        #[serde(default)]
        req: String,
        ids: Vec<String>,
        #[serde(default)]
        etags: Vec<Option<String>>,
        #[serde(default)]
        choices: MergeChoices,
    },
    /// Cancel the `merge` whose `req` is `merge`, while nothing is written;
    /// reply `saved` (`too_late` when it is).
    UndoMerge {
        #[serde(default)]
        req: String,
        merge: String,
    },
    /// These are different people: never suggest them together again;
    /// reply `saved`.
    NotSame {
        #[serde(default)]
        req: String,
        ids: Vec<String>,
    },
    /// The desktop's file chooser for a picture; reply `picked`.
    PickPhoto {
        #[serde(default)]
        req: String,
    },
    /// Sync every account now.
    Sync,
    /// Stop the service.
    Quit,
    /// The accounts page (each answered `contacts_done`).
    AccountAdd {
        #[serde(default)]
        req: String,
        form: ContactsAccountForm,
    },
    AccountTest {
        #[serde(default)]
        req: String,
        #[serde(default)]
        account: Option<String>,
        #[serde(default)]
        form: Option<ContactsAccountForm>,
    },
    AccountLogin {
        #[serde(default)]
        req: String,
        account: String,
        #[serde(default)]
        form: Option<ContactsAccountForm>,
    },
    AccountAnswer {
        #[serde(default)]
        req: String,
        #[serde(default)]
        address: Option<String>,
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        field: Option<String>,
        #[serde(default)]
        secret: Option<String>,
    },
    AccountCancel {
        #[serde(default)]
        req: String,
    },
    AccountLogout {
        #[serde(default)]
        req: String,
        account: String,
    },
    AccountRemove {
        #[serde(default)]
        req: String,
        account: String,
    },
}

/// Service → client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// First on every connection.
    Hello {
        version: u32,
        pid: u32,
        #[serde(default)]
        build: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        exe: String,
        /// `FEATURES`; absent from an older service.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        features: Vec<String>,
    },
    /// The state (never a contact), on connect and on change.
    State {
        contacts: Box<ContactsInfo>,
    },
    /// Contacts or groups changed: ask again.
    Changed,
    Contacts {
        req: String,
        contacts: Vec<ContactRow>,
    },
    Contact {
        req: String,
        contact: Option<Box<Contact>>,
    },
    Groups {
        req: String,
        groups: Vec<Group>,
    },
    Completions {
        req: String,
        items: Vec<Completion>,
    },
    Expanded {
        req: String,
        expanded: Option<Expanded>,
    },
    Found {
        req: String,
        items: Vec<Found>,
    },
    Duplicates {
        req: String,
        items: Vec<Duplicate>,
    },
    MergePreview {
        req: String,
        preview: Option<Box<MergePreview>>,
        #[serde(default)]
        error: Option<String>,
    },
    /// A write's answer: `id` the saved one; `error` a kind (`conflict`,
    /// `read_only`, `offline`, `not_found`, `bad_request`, …).
    Saved {
        req: String,
        ok: bool,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        error: Option<String>,
    },
    /// The picked file (empty: none); `fallback`: the desktop has no file
    /// chooser, the window shows its own.
    Picked {
        req: String,
        path: String,
        #[serde(default)]
        fallback: bool,
    },
    /// The answer to an `account_*` request.
    ContactsDone {
        req: String,
        ok: bool,
        #[serde(default)]
        error: Option<String>,
    },
    Error {
        message: String,
    },
    /// The service stops because someone asked.
    Bye,
}

pub fn line<T: Serialize>(m: &T) -> String {
    let mut s = serde_json::to_string(m).unwrap_or_default();
    s.push('\n');
    s
}

#[cfg(test)]
mod tests;
