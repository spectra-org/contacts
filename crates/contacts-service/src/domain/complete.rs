//! Address completion for Mail: groups whose name matches, then people
//! with an address, ranked by how often they were sent to (`used`), then
//! by how well they match. One row per address, the preferred one first.

use std::collections::HashMap;

use spectra_contacts_core::model::Completion;

use super::card;
use super::index::{Index, fold};

pub const DEFAULT_LIMIT: usize = 8;
pub const MAX_LIMIT: usize = 50;

/// 3: a word of the name starts with it, 2: the address does, 1: within.
fn score(words: &[String], name: &str, email: &str) -> u32 {
    let (n, e) = (fold(name), fold(email));
    let mut total = 0;
    for w in words {
        let s = if n.split_whitespace().any(|x| x.starts_with(w.as_str())) {
            3
        } else if e.starts_with(w.as_str()) {
            2
        } else if n.contains(w.as_str()) || e.contains(w.as_str()) {
            1
        } else {
            return 0;
        };
        total += s;
    }
    total
}

impl Index {
    pub fn complete(
        &self,
        query: &str,
        limit: Option<usize>,
        used: &HashMap<String, u32>,
    ) -> Vec<Completion> {
        let limit = limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
        let words: Vec<String> = query.split_whitespace().map(fold).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut groups: Vec<(u32, Completion)> = self
            .groups()
            .into_iter()
            .filter(|g| g.with_email > 0)
            .filter_map(|g| {
                let s = score(&words, &g.name, "");
                (s > 0).then_some({
                    (
                        s,
                        Completion::Group {
                            members: g.members.len() as u32,
                            with_email: g.with_email,
                            id: g.id,
                            name: g.name,
                            book: g.book,
                        },
                    )
                })
            })
            .collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.0));
        let mut people: Vec<(u32, u32, Completion)> = Vec::new();
        for e in self.people() {
            let name = card::display_name(&e.card);
            let pref = card::preferred_email(&e.card);
            let mut mails: Vec<String> =
                card::emails(&e.card).into_iter().map(|l| l.value).collect();
            if let Some(p) = &pref {
                mails.retain(|m| m != p);
                mails.insert(0, p.clone());
            }
            for m in mails {
                let s = score(&words, &name, &m);
                if s == 0 {
                    continue;
                }
                let u = used.get(&m.to_lowercase()).copied().unwrap_or(0);
                people.push((
                    u,
                    s,
                    Completion::Contact {
                        id: e.id.clone(),
                        name: name.clone(),
                        email: m,
                        book: e.book.clone(),
                        photo: e.photo.clone().unwrap_or_default(),
                    },
                ));
            }
        }
        people.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
        groups
            .into_iter()
            .map(|(_, c)| c)
            .chain(people.into_iter().map(|(_, _, c)| c))
            .take(limit)
            .collect()
    }
}
