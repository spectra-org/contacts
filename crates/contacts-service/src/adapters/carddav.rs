//! `Remote` over CardDAV (RFC 6352): discovery from the account's address
//! (or `.well-known/carddav`), the address books under the home set, sync
//! by sync-collection (RFC 6578) with a full ETag listing as the fallback,
//! writes with ETag preconditions.

use std::collections::HashMap;

use spectra_dav::xml::{self, CARDDAV, DAV};
use spectra_dav::{Dav, DavError, Put, Service, last_segment, resolve, writable};

use crate::ports::{Changes, Remote, RemoteBook, RemoteCard};

pub const VCARD: &str = "text/vcard; charset=utf-8";

const PROPFIND_BOOKS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:displayname/><d:current-user-privilege-set/></d:prop></d:propfind>"#;

pub struct CardDav {
    pub dav: Dav,
    /// The account's address (a Nextcloud's `/remote.php/dav`).
    pub url: String,
}

impl CardDav {
    async fn home(&self) -> Result<String, DavError> {
        Ok(self.dav.discover(&self.url, Service::CardDav).await?.home)
    }
}

impl Remote for CardDav {
    async fn books(&self) -> Result<Vec<RemoteBook>, DavError> {
        let home = self.home().await?;
        let (at, r) = self.dav.propfind(&home, "1", PROPFIND_BOOKS).await?;
        let book = xml::key(CARDDAV, "addressbook");
        let mut out: Vec<RemoteBook> = r
            .iter()
            .filter(|x| {
                x.prop(DAV, "resourcetype")
                    .is_some_and(|p| p.children.contains(&book))
            })
            .filter_map(|x| {
                let url = resolve(&at, &x.href)?;
                Some(RemoteBook {
                    id: last_segment(&url),
                    name: x.text(DAV, "displayname").filter(|n| !n.trim().is_empty()),
                    writable: writable(x),
                    url,
                })
            })
            .filter(|b| !b.id.is_empty())
            .collect();
        if out.is_empty() {
            return Err(DavError::NoHome(Service::CardDav));
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    async fn changes(
        &self,
        book: &str,
        token: Option<&str>,
        known: &[(String, Option<String>)],
    ) -> Result<Changes, DavError> {
        let held: HashMap<&str, Option<&str>> = known
            .iter()
            .map(|(u, e)| (u.as_str(), e.as_deref()))
            .collect();
        let moved = |u: &str, e: &Option<String>| e.is_none() || held.get(u) != Some(&e.as_deref());
        let delta = match self.dav.sync_collection(book, token).await {
            Ok(d) => d,
            // No sync-collection here: list every ETag instead.
            Err(DavError::Forbidden | DavError::Status(400 | 403 | 405 | 501))
                if token.is_none() =>
            {
                None
            }
            Err(e) => return Err(e),
        };
        let (token, full, listed, removed) = match delta {
            Some(d) => (Some(d.token), token.is_none(), d.changed, d.removed),
            None => {
                let all = self.dav.etags(book).await?;
                let gone = known
                    .iter()
                    .filter(|(u, _)| !all.iter().any(|(a, _)| a == u))
                    .map(|(u, _)| u.clone())
                    .collect();
                (None, true, all, gone)
            }
        };
        let fetch: Vec<String> = listed
            .iter()
            .filter(|(u, e)| moved(u, e))
            .map(|(u, _)| u.clone())
            .collect();
        let changed = self
            .dav
            .multiget(Service::CardDav, book, &fetch)
            .await?
            .into_iter()
            .map(|o| RemoteCard {
                url: o.url,
                etag: o.etag,
                data: o.data,
            })
            .collect();
        let mut removed: Vec<String> = removed;
        if full {
            removed.extend(
                known
                    .iter()
                    .filter(|(u, _)| !listed.iter().any(|(l, _)| l == u))
                    .map(|(u, _)| u.clone()),
            );
            removed.sort();
            removed.dedup();
        }
        Ok(Changes {
            token,
            full,
            changed,
            removed,
        })
    }

    async fn put(
        &self,
        url: &str,
        vcard: &str,
        etag: Option<&str>,
    ) -> Result<Option<String>, DavError> {
        let cond = match etag {
            Some(e) => Put::Over(e.into()),
            None => Put::Create,
        };
        self.dav.put(url, VCARD, vcard, cond).await
    }

    async fn delete(&self, url: &str, etag: Option<&str>) -> Result<(), DavError> {
        self.dav.delete(url, etag).await
    }

    // The kit's transport reads a body as text: an image that is no UTF-8
    // fails here (no photo, initials) until it carries bytes.
    async fn photo(&self, url: &str) -> Result<Vec<u8>, DavError> {
        let (_, r) = self.dav.send(spectra_dav::Request::new("GET", url)).await?;
        Ok(r.body.into_bytes())
    }
}

#[cfg(test)]
pub mod tests;
