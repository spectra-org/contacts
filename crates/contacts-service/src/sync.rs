//! One account's sync: its address books from the server, each brought up
//! to date in the store (sync-collection, else the ETag listing), books
//! turned off or gone dropped. And a change's card writes, sent and kept.

use spectra_contacts_core::config::Account;

use crate::adapters::sqlite::{BookRow, Db};
use crate::domain::Index;
use crate::domain::groups::edit::Write;
use crate::ports::{DavError, Remote};

#[derive(Debug)]
pub enum SyncError {
    Dav(DavError),
    Store(rusqlite::Error),
}

impl SyncError {
    /// The wire's error kind.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Dav(e) => e.kind(),
            Self::Store(_) => "store",
        }
    }
}

impl From<DavError> for SyncError {
    fn from(e: DavError) -> Self {
        Self::Dav(e)
    }
}

impl From<rusqlite::Error> for SyncError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Store(e)
    }
}

/// The book keys the account keeps.
pub async fn sync_account<R: Remote>(
    r: &R,
    db: &mut Db,
    a: &Account,
    recently: bool,
) -> Result<Vec<String>, SyncError> {
    let books = r.books().await?;
    let mut keep = Vec::new();
    for b in books.iter().filter(|b| a.book_on(&b.id, recently)) {
        let key = format!("{}/{}", a.name, b.id);
        db.set_book(&BookRow {
            key: key.clone(),
            account: a.name.clone(),
            id: b.id.clone(),
            name: b.name.clone().unwrap_or_else(|| b.id.clone()),
            url: b.url.clone(),
            token: None,
            writable: b.writable,
        })?;
        sync_book(r, db, &key).await?;
        keep.push(key);
    }
    for old in db.books()?.into_iter().filter(|b| b.account == a.name) {
        if !keep.contains(&old.key) {
            db.remove_book(&old.key)?;
        }
    }
    Ok(keep)
}

pub async fn sync_book<R: Remote>(r: &R, db: &mut Db, key: &str) -> Result<(), SyncError> {
    let Some(book) = db.book(key)? else {
        return Ok(());
    };
    let known = db.known(key)?;
    let c = r.changes(&book.url, book.token.as_deref(), &known).await?;
    db.apply(key, &c)?;
    Ok(())
}

/// A new card's file name.
pub fn new_uid() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "spectra-{t:x}-{:x}-{:x}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

/// Sends `writes` in order and keeps each in the store; the id of the last
/// card written. Stops at the first refusal.
pub async fn send<R: Remote>(
    r: &R,
    db: &mut Db,
    ix: &Index,
    writes: Vec<Write>,
) -> Result<Option<String>, SyncError> {
    let mut last = None;
    for w in writes {
        match w {
            Write::Put {
                id,
                book,
                card,
                etag,
            } => {
                let url = match id.as_deref().and_then(|i| ix.get(i)) {
                    Some(e) => e.href.clone(),
                    None => {
                        let b = db.book(&book)?.ok_or(DavError::NotFound)?;
                        let uid = card.uid();
                        let file = if uid.is_empty() { new_uid() } else { uid };
                        format!("{}/{}.vcf", b.url.trim_end_matches('/'), file)
                    }
                };
                let data = card.write();
                let etag = r.put(&url, &data, etag.as_deref()).await?;
                last = Some(db.put_card(&book, &url, etag.as_deref(), &data)?);
            }
            Write::Delete { id, etag } => {
                if let Some(e) = ix.get(&id) {
                    r.delete(&e.href, etag.as_deref()).await?;
                }
                db.delete_card(&id)?;
                last = Some(id);
            }
        }
    }
    Ok(last)
}

#[cfg(test)]
mod tests;
