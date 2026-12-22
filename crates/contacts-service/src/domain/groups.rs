//! Groups, whatever the server stores: Nextcloud's CATEGORIES on each
//! member, a vCard 4 group card (`KIND:group`, `MEMBER:urn:uuid:…`) or
//! Apple's (`X-ADDRESSBOOKSERVER-KIND:group`). Expanding one gives each
//! member's preferred address once; group cards may nest (a cycle is cut).

pub mod edit;

use std::collections::{BTreeMap, HashSet};

use spectra_contacts_core::model::{Address, Expanded, Group, Skipped};

use super::card;
use super::index::{Entry, Index};

pub const CATEGORY: &str = "cat:";

/// A categories group's id.
pub fn category_id(book: &str, name: &str) -> String {
    format!("{CATEGORY}{book}:{name}")
}

/// A categories group id's book and name.
pub fn parse_category(id: &str) -> Option<(&str, &str)> {
    id.strip_prefix(CATEGORY)?.split_once(':')
}

fn source(e: &Entry) -> &'static str {
    if e.card.first("X-ADDRESSBOOKSERVER-KIND").is_some() {
        "apple"
    } else {
        "kind"
    }
}

impl Index {
    /// Every group, by name.
    pub fn groups(&self) -> Vec<Group> {
        let mut cats: BTreeMap<(String, String), Vec<&Entry>> = BTreeMap::new();
        for e in self.people() {
            for c in e.card.list("CATEGORIES") {
                cats.entry((e.book.clone(), c)).or_default().push(e);
            }
        }
        let mut out: Vec<Group> = cats
            .into_iter()
            .map(|((book, name), es)| Group {
                id: category_id(&book, &name),
                with_email: es
                    .iter()
                    .filter(|e| card::preferred_email(&e.card).is_some())
                    .count() as u32,
                members: es.iter().map(|e| e.id.clone()).collect(),
                writable: es.iter().all(|e| e.writable),
                name,
                book,
                source: "categories".into(),
            })
            .collect();
        for e in self.entries.iter().filter(|e| e.is_group()) {
            let x = self.expand(&e.id).unwrap_or_default();
            out.push(Group {
                id: e.id.clone(),
                name: card::display_name(&e.card),
                book: e.book.clone(),
                source: source(e).into(),
                members: self
                    .card_members(e)
                    .into_iter()
                    .map(|m| m.id.clone())
                    .collect(),
                with_email: x.addresses.len() as u32,
                writable: e.writable,
            });
        }
        out.sort_by_cached_key(|g| (super::index::fold(&g.name), g.id.clone()));
        out
    }

    pub fn group(&self, id: &str) -> Option<Group> {
        self.groups().into_iter().find(|g| g.id == id)
    }

    /// A group card's members that are cards here.
    fn card_members(&self, g: &Entry) -> Vec<&Entry> {
        card::members(&g.card)
            .iter()
            .filter(|m| !m.starts_with("mailto:"))
            .filter_map(|m| self.by_uid(&g.book, m))
            .collect()
    }

    /// The people of a group (rows of the list).
    pub fn member_rows(&self, id: &str) -> Vec<spectra_contacts_core::model::ContactRow> {
        let Some(g) = self.group(id) else {
            return Vec::new();
        };
        let mut rows: Vec<_> = g
            .members
            .iter()
            .filter_map(|m| self.get(m))
            .filter(|e| !e.is_group())
            .map(Index::row)
            .collect();
        rows.sort_by_cached_key(|r| super::index::fold(&r.name));
        rows
    }

    /// A group to the addresses it sends to: each person's preferred
    /// address once (case ignored), members of nested group cards too;
    /// people without one in `skipped`.
    pub fn expand(&self, id: &str) -> Option<Expanded> {
        let mut x = Expanded {
            group: id.into(),
            ..Default::default()
        };
        let mut seen = HashSet::new();
        let mut people: Vec<&Entry> = Vec::new();
        let mut mailto: Vec<String> = Vec::new();
        if let Some((book, name)) = parse_category(id) {
            x.name = name.into();
            people = self
                .people()
                .filter(|e| e.book == book && e.card.list("CATEGORIES").iter().any(|c| c == name))
                .collect();
            if people.is_empty() {
                return None;
            }
        } else {
            let g = self.get(id).filter(|e| e.is_group())?;
            x.name = card::display_name(&g.card);
            let mut visited = HashSet::from([g.id.clone()]);
            self.walk(g, &mut visited, &mut people, &mut mailto);
        }
        for e in people {
            match card::preferred_email(&e.card) {
                Some(m) if seen.insert(m.to_lowercase()) => x.addresses.push(Address {
                    id: e.id.clone(),
                    name: card::display_name(&e.card),
                    email: m,
                }),
                Some(_) => {}
                None => x.skipped.push(Skipped {
                    id: e.id.clone(),
                    name: card::display_name(&e.card),
                    reason: "no_email".into(),
                }),
            }
        }
        for m in mailto {
            if seen.insert(m.to_lowercase()) {
                x.addresses.push(Address {
                    email: m,
                    ..Default::default()
                });
            }
        }
        Some(x)
    }

    fn walk<'a>(
        &'a self,
        g: &'a Entry,
        visited: &mut HashSet<String>,
        people: &mut Vec<&'a Entry>,
        mailto: &mut Vec<String>,
    ) {
        for m in card::members(&g.card) {
            if let Some(a) = m.strip_prefix("mailto:") {
                mailto.push(a.to_string());
                continue;
            }
            let Some(e) = self.by_uid(&g.book, &m) else {
                continue;
            };
            if !visited.insert(e.id.clone()) {
                continue;
            }
            if e.is_group() {
                self.walk(e, visited, people, mailto);
            } else {
                people.push(e);
            }
        }
    }
}

#[cfg(test)]
mod tests;
