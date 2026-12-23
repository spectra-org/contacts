//! One account's sync: its address books from the server, each brought up
//! to date in the store (sync-collection, else the ETag listing), books
//! turned off or gone dropped. And a change's card writes, sent and kept.

use std::collections::HashSet;

use spectra_contacts_core::config::{Account, BookRef, Config};

use crate::adapters::photos::Photos;
use crate::adapters::sqlite::{BookRow, Db};
use crate::domain::Index;
use crate::domain::groups::edit::Write;
use crate::domain::photo::{self, Photo};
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

/// What an account's sync left: the books kept, and those the config
/// hides (listed for the accounts page, never synced or stored).
#[derive(Debug, Default)]
pub struct Synced {
    pub keep: Vec<String>,
    pub hidden: Vec<BookRow>,
}

pub async fn sync_account<R: Remote>(
    r: &R,
    db: &mut Db,
    cfg: &Config,
    a: &Account,
) -> Result<Synced, SyncError> {
    let books = r.books().await?;
    let mut out = Synced::default();
    for b in &books {
        let key = format!("{}/{}", a.name, b.id);
        let row = BookRow {
            key: key.clone(),
            account: a.name.clone(),
            id: b.id.clone(),
            name: b.name.clone().unwrap_or_else(|| b.id.clone()),
            url: b.url.clone(),
            token: None,
            writable: b.writable,
        };
        let shown = cfg.book_shown(
            a,
            BookRef {
                id: &b.id,
                name: &row.name,
                url: &b.url,
            },
        );
        if !shown {
            out.hidden.push(row);
            continue;
        }
        db.set_book(&row)?;
        sync_book(r, db, &key).await?;
        out.keep.push(key);
    }
    for old in db.books()?.into_iter().filter(|b| b.account == a.name) {
        if !out.keep.contains(&old.key) {
            db.remove_book(&old.key)?;
        }
    }
    Ok(out)
}

/// The most linked photos fetched in one sync.
pub const MAX_FETCH: usize = 100;

/// Fetches the photos the account's cards link to on its own server that
/// have no thumbnail yet (a link elsewhere is never fetched: it would tell
/// that server who looks, and the sign-in is not sent there); `failed`
/// keys are not asked again (a new card version is a new key). How many
/// were made.
pub async fn sync_photos<R: Remote>(
    r: &R,
    db: &mut Db,
    photos: &Photos,
    a: &Account,
    failed: &mut HashSet<String>,
) -> Result<usize, SyncError> {
    let origin = |u: &str| spectra_dav::origin(u).map(str::to_ascii_lowercase);
    let own = origin(&a.url);
    let prefix = format!("{}/", a.name);
    // Asked first: the store is not held across the requests.
    let want: Vec<(String, String)> = db
        .entries()?
        .iter()
        .filter(|e| e.book.starts_with(&prefix))
        .filter_map(|e| {
            match (
                photo::key(&e.card, e.etag.as_deref()),
                photo::photo(&e.card),
            ) {
                (Some(k), Some(Photo::Uri(u))) => Some((k, u)),
                _ => None,
            }
        })
        .filter(|(k, u)| {
            let here = origin(u);
            here.is_some() && here == own && !failed.contains(k) && photos.have(k).is_none()
        })
        .take(MAX_FETCH)
        .collect();
    let mut made = 0;
    for (key, url) in want {
        match r.photo(&url).await {
            Ok(b) if photos.put(&key, &b).is_some() => made += 1,
            Err(DavError::Net(n)) => return Err(DavError::Net(n).into()),
            _ => {
                failed.insert(key);
            }
        }
    }
    Ok(made)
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
