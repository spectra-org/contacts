//! The writes clients ask for: planned by the domain on the index as it
//! is, sent to the account's server with the cards' ETags, kept in the
//! store; then the index is rebuilt and clients told. `used` counts too.

use spectra_contacts_core::model::ContactInput;
use spectra_rt::sync::oneshot;

use super::Worker;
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
                let b = id.as_deref().and_then(book_of).or(book.clone());
                (
                    b,
                    edit::save_contact(&ix, id.as_deref(), book.as_deref(), contact, &uid)
                        .map(|w| vec![w]),
                )
            }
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
