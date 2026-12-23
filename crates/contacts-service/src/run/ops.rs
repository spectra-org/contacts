//! The writes clients ask for: planned by the domain on the index as it
//! is, sent to the account's server with the cards' ETags, kept in the
//! store; then the index is rebuilt and clients told. `used` counts too.

use spectra_contacts_core::config::{BookRef, Synced};
use spectra_contacts_core::model::ContactInput;
use spectra_rt::sync::oneshot;

use super::Worker;
use crate::domain::address;
use crate::domain::groups::edit::{self, Write};
use crate::sync::{SyncError, new_uid, send};

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Save {
        id: Option<String>,
        book: Option<String>,
        contact: ContactInput,
    },
    Delete(String),
    SaveGroup {
        id: Option<String>,
        book: Option<String>,
        name: String,
        members: Vec<String>,
    },
    DeleteGroup(String),
    Used(Vec<String>),
    AddAddress {
        id: String,
        address: String,
    },
    RemoveAddress {
        id: String,
        address: String,
    },
}

/// The saved card's id, or an error kind.
pub type Reply = Result<Option<String>, String>;

pub struct Request {
    pub op: Op,
    pub reply: Option<oneshot::Sender<Reply>>,
}

fn book_of(id: &str) -> Option<String> {
    if let Some((book, _)) = crate::domain::groups::parse_category(id) {
        return Some(book.into());
    }
    id.rsplit_once('/').map(|(b, _)| b.to_string())
}

impl Worker {
    pub(super) async fn handle(&mut self, r: Request) {
        let out = self.op(r.op).await;
        if let Some(tx) = r.reply {
            let _ = tx.send(out);
        }
    }

    async fn op(&mut self, op: Op) -> Reply {
        if let Op::Used(a) = &op {
            let now = (self.deps.clock)();
            self.db.used_add(a, now).map_err(|_| "store".to_string())?;
            self.reload();
            return Ok(None);
        }
        let ix = self.data.index();
        let uid = new_uid();
        let nextcloud = |book: &str| {
            let acct = book.split('/').next().unwrap_or("");
            self.cfg
                .accounts
                .iter()
                .any(|a| a.name == acct && spectra_contacts_core::accounts::is_nextcloud(&a.url))
        };
        let (book, writes): (Option<String>, Result<Vec<Write>, &str>) = match &op {
            Op::Save { id, book, contact } => {
                let book = match (id, book) {
                    (None, None) => self.book_for_new(),
                    _ => book.clone(),
                };
                let b = id.as_deref().and_then(book_of).or(book.clone());
                (
                    b,
                    edit::save_contact(&ix, id.as_deref(), book.as_deref(), contact, &uid)
                        .map(|w| vec![w]),
                )
            }
            Op::AddAddress { id, address } => (
                book_of(id),
                address::add(&ix, id, address).map(|w| w.into_iter().collect()),
            ),
            Op::RemoveAddress { id, address } => (
                book_of(id),
                address::remove(&ix, id, address).map(|w| w.into_iter().collect()),
            ),
            Op::Delete(id) => (book_of(id), edit::delete_contact(&ix, id).map(|w| vec![w])),
            Op::SaveGroup {
                id,
                book,
                name,
                members,
            } => {
                let b = id.as_deref().and_then(book_of).or(book.clone());
                let nc = b.as_deref().is_some_and(nextcloud);
                (
                    b,
                    edit::save(&ix, id.as_deref(), book.as_deref(), name, members, nc, &uid),
                )
            }
            Op::DeleteGroup(id) => (book_of(id), edit::delete(&ix, id)),
            Op::Used(_) => unreachable!(),
        };
        let writes = writes.map_err(str::to_string)?;
        if writes.is_empty() {
            // Nothing to change (the address is there, or gone already).
            return Ok(match &op {
                Op::AddAddress { id, .. } | Op::RemoveAddress { id, .. } => Some(id.clone()),
                _ => None,
            });
        }
        let book = book.ok_or("bad_request")?;
        let acct = book.split('/').next().unwrap_or_default().to_string();
        let a = self
            .cfg
            .accounts
            .iter()
            .find(|a| a.name == acct)
            .cloned()
            .ok_or("not_found")?;
        let remote = self.remote(&a).await.map_err(|e| e.kind().to_string())?;
        let r = send(&remote, &mut self.db, &ix, writes).await;
        // The server's own copy (it may have changed what was sent).
        let _ = crate::sync::sync_book(&remote, &mut self.db, &book).await;
        self.reload();
        match r {
            Ok(id) => {
                eprintln!("contacts: {acct}: saved");
                Ok(id)
            }
            Err(e) => {
                eprintln!("contacts: {acct}: a write failed: {}", e.kind());
                Err(match e {
                    SyncError::Dav(spectra_dav::DavError::Forbidden) => "read_only".into(),
                    SyncError::Dav(spectra_dav::DavError::Net(_)) => "offline".into(),
                    e => e.kind().into(),
                })
            }
        }
    }
}

impl Worker {
    /// A new contact with no book: `default_book`, else the first writable
    /// book of the first account (C3).
    fn book_for_new(&self) -> Option<String> {
        let rows = self.db.books().unwrap_or_default();
        let books: Vec<Synced> = rows
            .iter()
            .map(|b| Synced {
                account: &b.account,
                book: BookRef {
                    id: &b.id,
                    name: &b.name,
                    url: &b.url,
                },
                writable: b.writable,
            })
            .collect();
        let got = self.cfg.book_for_new(&books);
        if got.is_none() {
            eprintln!("contacts: no writable address book for a new contact");
        }
        got
    }
}
