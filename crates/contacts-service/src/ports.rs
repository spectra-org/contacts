//! What the sync needs from the outside, named as ports: an address book
//! server (`Remote`). The CardDAV adapter gives it; tests give it the kit's
//! fake DAV server through the same adapter.

use std::future::Future;

pub use spectra_dav::DavError;

/// An address book on the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteBook {
    /// The last part of its path.
    pub id: String,
    pub url: String,
    pub name: Option<String>,
    pub writable: bool,
}

/// A card as the server has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCard {
    pub url: String,
    pub etag: Option<String>,
    pub data: String,
}

/// What changed in a book since the last sync.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// The next sync's token (none: the server has no sync-collection).
    pub token: Option<String>,
    /// The book's whole content was listed: cards not named are gone.
    pub full: bool,
    pub changed: Vec<RemoteCard>,
    /// Card URLs gone.
    pub removed: Vec<String>,
}

pub trait Remote {
    /// The user's address books.
    fn books(&self) -> impl Future<Output = Result<Vec<RemoteBook>, DavError>>;
    /// Changes since `token`; `known` the card URLs and ETags held now (a
    /// full listing fetches only the cards whose ETag moved).
    fn changes(
        &self,
        book: &str,
        token: Option<&str>,
        known: &[(String, Option<String>)],
    ) -> impl Future<Output = Result<Changes, DavError>>;
    /// Writes a card; `etag` the version it replaces (none: a new one).
    /// The new ETag when the server says.
    fn put(
        &self,
        url: &str,
        vcard: &str,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Option<String>, DavError>>;
    fn delete(&self, url: &str, etag: Option<&str>) -> impl Future<Output = Result<(), DavError>>;
    /// A photo the card links to, at most `photos::MAX_BYTES`; only on the
    /// account's own server (elsewhere: `DavError::Redirect`, nothing sent).
    fn photo(&self, url: &str) -> impl Future<Output = Result<Vec<u8>, DavError>>;
}

/// What the desktop's file chooser answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Chosen {
    File(std::path::PathBuf),
    Cancelled,
    /// No chooser here (no portal, or one without a FileChooser): the
    /// window shows its own dialog.
    Unavailable,
}

/// Asks for a picture and waits until the chooser closes.
pub trait Chooser: Send + Sync {
    fn pick(&self) -> spectra_rt::BoxFuture<'_, Result<Chosen, String>>;
}
