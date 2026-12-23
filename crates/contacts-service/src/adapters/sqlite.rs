//! The local store: every synced card as the server sent it, the address
//! books with their sync tokens, and how often addresses were sent to
//! (`used`, for completion). `<state>/contacts/contacts.db`, private to the
//! user. Names and addresses stay here and in the service's memory.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::domain::Entry;
use crate::domain::vcard::Card;
use crate::ports::Changes;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS books (
    key TEXT PRIMARY KEY, account TEXT NOT NULL, id TEXT NOT NULL,
    name TEXT NOT NULL, url TEXT NOT NULL, token TEXT, writable INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS cards (
    id TEXT PRIMARY KEY, book TEXT NOT NULL, href TEXT NOT NULL, etag TEXT, data TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS cards_book ON cards(book);
CREATE TABLE IF NOT EXISTS used (
    email TEXT PRIMARY KEY, count INTEGER NOT NULL, last INTEGER NOT NULL
);
PRAGMA user_version = 1;
";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookRow {
    /// `<account>/<id>`.
    pub key: String,
    pub account: String,
    pub id: String,
    pub name: String,
    pub url: String,
    pub token: Option<String>,
    pub writable: bool,
}

pub struct Db {
    conn: Connection,
}

/// A card's id from its book and URL: `<book>/<file>`.
pub fn card_id(book: &str, url: &str) -> String {
    format!("{book}/{}", spectra_dav::last_segment(url))
}

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let conn = Connection::open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        Self::with(conn)
    }

    pub fn memory() -> rusqlite::Result<Self> {
        Self::with(Connection::open_in_memory()?)
    }

    fn with(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    pub fn books(&self) -> rusqlite::Result<Vec<BookRow>> {
        let mut st = self.conn.prepare(
            "SELECT key, account, id, name, url, token, writable FROM books ORDER BY key",
        )?;
        st.query_map([], |r| {
            Ok(BookRow {
                key: r.get(0)?,
                account: r.get(1)?,
                id: r.get(2)?,
                name: r.get(3)?,
                url: r.get(4)?,
                token: r.get(5)?,
                writable: r.get(6)?,
            })
        })?
        .collect()
    }

    pub fn book(&self, key: &str) -> rusqlite::Result<Option<BookRow>> {
        Ok(self.books()?.into_iter().find(|b| b.key == key))
    }

    /// Adds or updates a book; its token stays unless the URL moved.
    pub fn set_book(&self, b: &BookRow) -> rusqlite::Result<()> {
        let old: Option<String> = self
            .conn
            .query_row("SELECT url FROM books WHERE key = ?1", [&b.key], |r| {
                r.get(0)
            })
            .optional()?;
        if old.as_deref().is_some_and(|u| u != b.url) {
            self.remove_book(&b.key)?;
        }
        self.conn.execute(
            "INSERT INTO books (key, account, id, name, url, token, writable) VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)
             ON CONFLICT(key) DO UPDATE SET name = excluded.name, writable = excluded.writable",
            params![b.key, b.account, b.id, b.name, b.url, b.writable],
        )?;
        Ok(())
    }

    pub fn remove_book(&self, key: &str) -> rusqlite::Result<()> {
        self.conn
            .execute("DELETE FROM cards WHERE book = ?1", [key])?;
        self.conn
            .execute("DELETE FROM books WHERE key = ?1", [key])?;
        Ok(())
    }

    /// Books of accounts not in `keep`, and books of an account not in its
    /// `books` list, go with their cards.
    pub fn retain_books(&self, keep: &[String]) -> rusqlite::Result<usize> {
        let gone: Vec<String> = self
            .books()?
            .into_iter()
            .filter(|b| !keep.contains(&b.key))
            .map(|b| b.key)
            .collect();
        for k in &gone {
            self.remove_book(k)?;
        }
        Ok(gone.len())
    }

    /// The card URLs and ETags held for a book.
    pub fn known(&self, book: &str) -> rusqlite::Result<Vec<(String, Option<String>)>> {
        let mut st = self
            .conn
            .prepare("SELECT href, etag FROM cards WHERE book = ?1 ORDER BY href")?;
        st.query_map([book], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect()
    }

    /// A sync's result, at once: changed cards in, removed ones out, the
    /// new token.
    pub fn apply(&mut self, book: &str, c: &Changes) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        for u in &c.removed {
            tx.execute(
                "DELETE FROM cards WHERE book = ?1 AND href = ?2",
                params![book, u],
            )?;
        }
        for x in &c.changed {
            tx.execute(
                "INSERT OR REPLACE INTO cards (id, book, href, etag, data) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![card_id(book, &x.url), book, x.url, x.etag, x.data],
            )?;
        }
        tx.execute(
            "UPDATE books SET token = ?2 WHERE key = ?1",
            params![book, c.token],
        )?;
        tx.commit()
    }

    /// One card after a write (`etag` none: the next sync fetches it).
    pub fn put_card(
        &self,
        book: &str,
        href: &str,
        etag: Option<&str>,
        data: &str,
    ) -> rusqlite::Result<String> {
        let id = card_id(book, href);
        self.conn.execute(
            "INSERT OR REPLACE INTO cards (id, book, href, etag, data) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, book, href, etag, data],
        )?;
        Ok(id)
    }

    pub fn delete_card(&self, id: &str) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM cards WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Every card that parses, with its book's rights.
    pub fn entries(&self) -> rusqlite::Result<Vec<Entry>> {
        let mut st = self.conn.prepare(
            "SELECT c.id, c.book, c.href, c.etag, c.data, b.writable FROM cards c JOIN books b ON b.key = c.book",
        )?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, bool>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for r in rows {
            let (id, book, href, etag, data, writable) = r?;
            if let Some(card) = Card::parse(&data) {
                out.push(Entry {
                    id,
                    book,
                    href,
                    etag,
                    card,
                    writable,
                    photo: None,
                });
            }
        }
        Ok(out)
    }

    pub fn counts(&self, book: &str) -> rusqlite::Result<u32> {
        self.conn
            .query_row("SELECT COUNT(*) FROM cards WHERE book = ?1", [book], |r| {
                r.get(0)
            })
    }

    /// Addresses sent to (lower case), at `now` (seconds).
    pub fn used_add(&self, addresses: &[String], now: u64) -> rusqlite::Result<()> {
        for a in addresses {
            let a = a.trim().to_lowercase();
            if a.is_empty() || !a.contains('@') {
                continue;
            }
            self.conn.execute(
                "INSERT INTO used (email, count, last) VALUES (?1, 1, ?2)
                 ON CONFLICT(email) DO UPDATE SET count = count + 1, last = excluded.last",
                params![a, now as i64],
            )?;
        }
        Ok(())
    }

    pub fn used(&self) -> rusqlite::Result<HashMap<String, u32>> {
        let mut st = self.conn.prepare("SELECT email, count FROM used")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    }
}

#[cfg(test)]
mod tests;
