//! Every synced card in memory, as the service answers from it: rows,
//! contacts, groups, completions. Built from the store at start and after
//! each sync; names and addresses stay in this process.

use std::collections::HashMap;

use spectra_contacts_core::model::{Contact, ContactRow};

use super::card::{self, Kind};
use super::vcard::Card;

/// One stored card.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// `<account>/<book>/<file>`.
    pub id: String,
    /// `<account>/<book>`.
    pub book: String,
    pub href: String,
    pub etag: Option<String>,
    pub card: Card,
    pub writable: bool,
    /// The photo's thumbnail file, once the service made it.
    pub photo: Option<String>,
}

impl Entry {
    pub fn is_group(&self) -> bool {
        card::kind(&self.card) == Kind::Group
    }
}

#[derive(Clone, Debug, Default)]
pub struct Index {
    pub entries: Vec<Entry>,
    by_id: HashMap<String, usize>,
    by_uid: HashMap<(String, String), usize>,
    any_uid: HashMap<String, usize>,
}

impl Index {
    pub fn new(mut entries: Vec<Entry>) -> Self {
        entries.sort_by_cached_key(|e| (fold(&card::display_name(&e.card)), e.id.clone()));
        let mut ix = Self {
            entries,
            ..Default::default()
        };
        for (i, e) in ix.entries.iter().enumerate() {
            ix.by_id.insert(e.id.clone(), i);
            let uid = e.card.uid();
            if !uid.is_empty() {
                ix.by_uid.insert((e.book.clone(), uid.clone()), i);
                ix.any_uid.entry(uid).or_insert(i);
            }
        }
        ix
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.by_id.get(id).map(|&i| &self.entries[i])
    }

    /// A member UID: the same book's card first, else any book's.
    pub fn by_uid(&self, book: &str, uid: &str) -> Option<&Entry> {
        self.by_uid
            .get(&(book.to_string(), uid.to_string()))
            .or_else(|| self.any_uid.get(uid))
            .map(|&i| &self.entries[i])
    }

    pub fn people(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| !e.is_group())
    }

    pub fn row(e: &Entry) -> ContactRow {
        let c = &e.card;
        ContactRow {
            id: e.id.clone(),
            name: card::display_name(c),
            email: card::preferred_email(c).unwrap_or_default(),
            phone: card::phones(c)
                .into_iter()
                .next()
                .map(|p| p.value)
                .unwrap_or_default(),
            book: e.book.clone(),
            org: c.parts("ORG").into_iter().next().unwrap_or_default(),
            photo: e.photo.clone().unwrap_or_default(),
        }
    }

    /// The list: people of `book` (all when none) matching `query` (every
    /// word in a name, address, number or organisation), by name.
    pub fn rows(&self, book: Option<&str>, query: &str) -> Vec<ContactRow> {
        let words: Vec<String> = query.split_whitespace().map(fold).collect();
        self.people()
            .filter(|e| book.is_none_or(|b| e.book == b))
            .map(Self::row)
            .filter(|r| {
                let hay = fold(&format!("{} {} {} {}", r.name, r.email, r.phone, r.org));
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect()
    }

    pub fn contact(&self, id: &str) -> Option<Contact> {
        let e = self.get(id)?;
        let c = &e.card;
        let n = card::name(c);
        let (org, department) = card::org(c);
        let groups = self
            .groups()
            .into_iter()
            .filter(|g| g.members.iter().any(|m| m == id))
            .map(|g| g.id)
            .collect();
        Some(Contact {
            id: e.id.clone(),
            book: e.book.clone(),
            uid: c.uid(),
            name: card::display_name(c),
            given: n.given,
            family: n.family,
            prefix: n.prefix,
            middle: n.middle,
            suffix: n.suffix,
            nickname: card::nickname(c),
            org,
            department,
            title: c.text("TITLE").unwrap_or_default(),
            role: c.text("ROLE").unwrap_or_default(),
            emails: card::emails(c),
            phones: card::phones(c),
            addresses: card::addresses(c),
            urls: card::urls(c),
            impps: card::impps(c),
            related: card::related(c),
            birthday: c.text("BDAY").unwrap_or_default(),
            anniversary: card::anniversary(c),
            etag: e.etag.clone(),
            note: c.text("NOTE").unwrap_or_default(),
            groups,
            writable: e.writable,
            photo: e.photo.clone().unwrap_or_default(),
            has_photo: crate::domain::photo::key(c, None).is_some(),
        })
    }
}

/// Lower case, common Latin accents dropped: "Tomás" matches "tomas".
pub fn fold(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' => o.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ę' => o.push('e'),
            'í' | 'ì' | 'î' | 'ï' | 'ī' => o.push('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' => o.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ū' => o.push('u'),
            'ç' | 'č' | 'ć' => o.push('c'),
            'ñ' | 'ń' => o.push('n'),
            'ß' => o.push_str("ss"),
            'š' | 'ś' => o.push('s'),
            'ž' | 'ź' | 'ż' => o.push('z'),
            'ł' => o.push('l'),
            c => o.push(c),
        }
    }
    o
}

#[cfg(test)]
pub mod tests;
