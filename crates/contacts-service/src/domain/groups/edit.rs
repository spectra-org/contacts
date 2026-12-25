//! A group change as the card writes it takes, in the form the group (or
//! for a new one, its address book) already uses. Pure: the service sends
//! the writes and syncs.

use spectra_contacts_core::model::ContactInput;

use super::parse_category;
use crate::domain::card::{self, Kind};
use crate::domain::index::{Entry, Index};
use crate::domain::vcard::{Card, Prop, escape};

/// One card write.
#[derive(Clone, Debug, PartialEq)]
pub enum Write {
    /// `id` none: a new card in `book`.
    Put {
        id: Option<String>,
        book: String,
        card: Card,
        etag: Option<String>,
    },
    Delete {
        id: String,
        etag: Option<String>,
    },
}

/// Why a change can't be made (the wire's error kinds).
pub type Refused = &'static str;

/// The form a new group takes in `book`: the one its groups use, else
/// categories on Nextcloud (its own app shows those), else a group card.
pub fn form_for(ix: &Index, book: &str, nextcloud: bool) -> &'static str {
    if let Some(g) = ix.entries.iter().find(|e| e.book == book && e.is_group()) {
        if g.card.first("X-ADDRESSBOOKSERVER-KIND").is_some() {
            return "apple";
        }
        return "kind";
    }
    let has_cats = ix
        .people()
        .any(|e| e.book == book && !e.card.list("CATEGORIES").is_empty());
    if has_cats || nextcloud {
        "categories"
    } else {
        "kind"
    }
}

fn put(e: &Entry, card: Card) -> Write {
    Write::Put {
        id: Some(e.id.clone()),
        book: e.book.clone(),
        card,
        etag: e.etag.clone(),
    }
}

fn people<'a>(ix: &'a Index, ids: &[String]) -> Result<Vec<&'a Entry>, Refused> {
    ids.iter()
        .map(|m| ix.get(m).filter(|e| !e.is_group()).ok_or("not_found"))
        .collect()
}

fn set_categories(e: &Entry, f: impl Fn(&mut Vec<String>)) -> Option<Write> {
    let before = e.card.list("CATEGORIES");
    let mut after = before.clone();
    f(&mut after);
    after.dedup();
    let (mut a, mut b) = (after.clone(), before.clone());
    a.sort();
    b.sort();
    if a == b {
        return None;
    }
    let mut c = e.card.clone();
    c.set_list("CATEGORIES", &after);
    Some(put(e, c))
}

fn member_props(form: &str, members: &[&Entry]) -> Vec<Prop> {
    let name = if form == "apple" {
        "X-ADDRESSBOOKSERVER-MEMBER"
    } else {
        "MEMBER"
    };
    members
        .iter()
        .map(|m| Prop::new(name, escape(&format!("urn:uuid:{}", m.card.uid()))))
        .collect()
}

/// Create (`id` none, in `book`) or change a group to `name` and exactly
/// `members` (contact ids). `uid` names a new group card.
pub fn save(
    ix: &Index,
    id: Option<&str>,
    book: Option<&str>,
    name: &str,
    members: &[String],
    nextcloud: bool,
    uid: &str,
) -> Result<Vec<Write>, Refused> {
    let name = name.trim();
    if name.is_empty() {
        return Err("bad_request");
    }
    // A nested group among the members stays as it is (below); only people
    // are chosen.
    let chosen: Vec<String> = members
        .iter()
        .filter(|m| !ix.get(m).is_some_and(Entry::is_group))
        .cloned()
        .collect();
    let want = people(ix, &chosen)?;
    match id {
        None => {
            let book = book.ok_or("bad_request")?;
            let form = form_for(ix, book, nextcloud);
            if form == "categories" {
                if want.is_empty() {
                    return Err("bad_request");
                }
                return categories(ix, book, None, Some(name), &want);
            }
            let (v, kind) = if form == "apple" {
                ("3.0", "X-ADDRESSBOOKSERVER-KIND")
            } else {
                ("4.0", "KIND")
            };
            let mut c = Card::new(uid, v);
            c.set_text(kind, "group");
            c.set_text("FN", name);
            if form == "apple" {
                c.set_text("N", name);
            }
            c.props.extend(member_props(form, &want));
            Ok(vec![Write::Put {
                id: None,
                book: book.into(),
                card: c,
                etag: None,
            }])
        }
        Some(gid) => match parse_category(gid) {
            Some((book, old)) => categories(ix, book, Some(old), Some(name), &want),
            None => {
                let g = ix.get(gid).filter(|e| e.is_group()).ok_or("not_found")?;
                if !g.writable {
                    return Err("read_only");
                }
                let mut c = g.card.clone();
                c.set_text("FN", name);
                let form = if c.first("X-ADDRESSBOOKSERVER-KIND").is_some() {
                    "apple"
                } else {
                    "kind"
                };
                // Members that are no known person (addresses, nested
                // groups, cards not synced) stay.
                let other: Vec<Prop> = c
                    .props
                    .iter()
                    .filter(|p| p.name == "MEMBER" || p.name == "X-ADDRESSBOOKSERVER-MEMBER")
                    .filter(|p| {
                        let v = p.text();
                        let uid = v.trim().strip_prefix("urn:uuid:").unwrap_or(v.trim());
                        ix.by_uid(&g.book, uid).is_none_or(Entry::is_group)
                    })
                    .cloned()
                    .collect();
                c.remove("MEMBER");
                c.remove("X-ADDRESSBOOKSERVER-MEMBER");
                c.props.extend(member_props(form, &want));
                c.props.extend(other);
                Ok(vec![put(g, c)])
            }
        },
    }
}

fn categories(
    ix: &Index,
    book: &str,
    old: Option<&str>,
    name: Option<&str>,
    want: &[&Entry],
) -> Result<Vec<Write>, Refused> {
    if want.iter().any(|e| e.book != book) {
        return Err("other_book");
    }
    let mut out = Vec::new();
    for e in ix.people().filter(|e| e.book == book) {
        let wanted = want.iter().any(|w| w.id == e.id);
        let w = set_categories(e, |cats| {
            if let Some(o) = old {
                cats.retain(|c| c != o);
            }
            if let Some(n) = name.filter(|_| wanted)
                && !cats.iter().any(|c| c == n)
            {
                cats.push(n.into());
            }
        });
        if let Some(w) = w {
            if !e.writable {
                return Err("read_only");
            }
            out.push(w);
        }
    }
    Ok(out)
}

/// Delete a group; its people stay.
pub fn delete(ix: &Index, id: &str) -> Result<Vec<Write>, Refused> {
    if let Some((book, name)) = parse_category(id) {
        let out = categories(ix, book, Some(name), None, &[])?;
        return if out.is_empty() {
            Err("not_found")
        } else {
            Ok(out)
        };
    }
    let g = ix.get(id).filter(|e| e.is_group()).ok_or("not_found")?;
    if !g.writable {
        return Err("read_only");
    }
    Ok(vec![Write::Delete {
        id: g.id.clone(),
        etag: g.etag.clone(),
    }])
}

/// Save a contact: an edit of `id` (with another `book`: moved there, the
/// new card first so a refusal loses nothing), or a new one in `book`
/// named `uid`.
pub fn save_contact(
    ix: &Index,
    id: Option<&str>,
    book: Option<&str>,
    input: &ContactInput,
    uid: &str,
) -> Result<Vec<Write>, Refused> {
    let named = [Some(&input.given), Some(&input.family), Some(&input.org)]
        .into_iter()
        .chain([input.middle.as_ref(), input.nickname.as_ref()])
        .flatten()
        .any(|s| !s.trim().is_empty());
    match id {
        Some(id) => {
            let e = ix.get(id).ok_or("not_found")?;
            if !e.writable || card::kind(&e.card) == Kind::Group {
                return Err("read_only");
            }
            // A card that came without a name may stay so (a picture, a
            // number); one with a name keeps one.
            let had = card::name(&e.card) != card::Name::default()
                || !card::org(&e.card).0.is_empty()
                || !card::nickname(&e.card).is_empty();
            if !named && had {
                return Err("bad_request");
            }
            if input.etag.is_some() && input.etag != e.etag {
                return Err("conflict");
            }
            let mut c = e.card.clone();
            card::apply(&mut c, input);
            Ok(match book.filter(|b| *b != e.book) {
                None => vec![put(e, c)],
                Some(to) => vec![
                    Write::Put {
                        id: None,
                        book: to.into(),
                        card: c,
                        etag: None,
                    },
                    Write::Delete {
                        id: e.id.clone(),
                        etag: e.etag.clone(),
                    },
                ],
            })
        }
        None if !named => Err("bad_request"),
        None => Ok(vec![Write::Put {
            id: None,
            book: book.ok_or("bad_request")?.into(),
            card: card::new_card(uid, input),
            etag: None,
        }]),
    }
}

/// Delete a contact (the group cards naming it keep a dangling member,
/// as other clients do).
pub fn delete_contact(ix: &Index, id: &str) -> Result<Write, Refused> {
    let e = ix.get(id).ok_or("not_found")?;
    if !e.writable {
        return Err("read_only");
    }
    Ok(Write::Delete {
        id: e.id.clone(),
        etag: e.etag.clone(),
    })
}

#[cfg(test)]
mod tests;
