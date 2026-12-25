//! Several cards of one person as one (C6): which one stays, what it then
//! holds, and the writes in their order: the kept card, the group cards
//! naming the others, then the others' deletes. A refusal along the way
//! leaves every card.

use spectra_contacts_core::model::{MergeCard, MergeChoices, MergePreview};

use super::card;
use super::groups::edit::{Refused, Write};
use super::index::{Entry, Index};
use super::vcard::{Card, escape};

mod lines;

/// The cards of `ids`, the one that stays first: the one with more on it,
/// then the newer `REV`, then the one in more groups.
fn cards<'a>(ix: &'a Index, ids: &[String]) -> Result<Vec<&'a Entry>, Refused> {
    let mut out: Vec<&Entry> = Vec::new();
    for id in ids {
        let e = ix.get(id).ok_or("not_found")?;
        if e.is_group() {
            return Err("bad_request");
        }
        if !e.writable {
            return Err("read_only");
        }
        if !out.iter().any(|o| o.id == e.id) {
            out.push(e);
        }
    }
    if out.len() < 2 {
        return Err("bad_request");
    }
    let weight = |e: &Entry| {
        let n = e
            .card
            .props
            .iter()
            .filter(|p| !["VERSION", "UID", "REV", "PRODID"].contains(&p.name.as_str()))
            .count();
        let groups = e.card.list("CATEGORIES").len();
        (n, e.card.text("REV").unwrap_or_default(), groups)
    };
    let keep = (1..out.len()).fold(0, |best, i| {
        if weight(out[i]) > weight(out[best]) {
            i
        } else {
            best
        }
    });
    out[..=keep].rotate_right(1);
    Ok(out)
}

pub fn card_of(e: &Entry) -> MergeCard {
    MergeCard {
        id: e.id.clone(),
        name: card::display_name(&e.card),
        book: e.book.clone(),
        photo: e.photo.clone().unwrap_or_default(),
        etag: e.etag.clone(),
    }
}

/// What merging `ids` would give with nothing chosen.
pub fn preview(ix: &Index, ids: &[String]) -> Result<MergePreview, Refused> {
    let from = cards(ix, ids)?;
    let m = lines::merge(&from, &MergeChoices::default());
    Ok(MergePreview {
        keep: from[0].id.clone(),
        name: card::display_name(&m.card),
        cards: from.iter().map(|e| card_of(e)).collect(),
        fields: m.fields,
        items: m.items,
    })
}

/// The writes of a merge.
pub fn plan(ix: &Index, ids: &[String], choices: &MergeChoices) -> Result<Vec<Write>, Refused> {
    let from = cards(ix, ids)?;
    let keep = from[0];
    let merged = lines::merge(&from, choices).card;
    let kept = merged.uid();
    let gone: Vec<String> = from[1..]
        .iter()
        .map(|e| e.card.uid())
        .filter(|u| !u.is_empty() && *u != kept)
        .collect();
    let mut out = vec![Write::Put {
        id: Some(keep.id.clone()),
        book: keep.book.clone(),
        card: merged,
        etag: keep.etag.clone(),
    }];
    for g in ix.entries.iter().filter(|e| e.is_group()) {
        if !card::members(&g.card).iter().any(|m| gone.contains(m)) {
            continue;
        }
        if !g.writable {
            return Err("read_only");
        }
        out.push(Write::Put {
            id: Some(g.id.clone()),
            book: g.book.clone(),
            card: repoint(&g.card, &gone, &kept),
            etag: g.etag.clone(),
        });
    }
    out.extend(from[1..].iter().map(|e| Write::Delete {
        id: e.id.clone(),
        etag: e.etag.clone(),
    }));
    Ok(out)
}

/// A group card with `gone` members naming `kept`, each once.
fn repoint(group: &Card, gone: &[String], kept: &str) -> Card {
    let mut c = group.clone();
    let mut seen = Vec::new();
    c.props.retain_mut(|p| {
        if p.name != "MEMBER" && p.name != "X-ADDRESSBOOKSERVER-MEMBER" {
            return true;
        }
        let v = p.text();
        let v = v.trim();
        let uid = v.strip_prefix("urn:uuid:").unwrap_or(v).to_string();
        let uid = if gone.contains(&uid) {
            p.value = escape(&format!("urn:uuid:{kept}"));
            kept.to_string()
        } else {
            uid
        };
        let new = !seen.contains(&uid);
        seen.push(uid);
        new
    });
    c
}

#[cfg(test)]
mod tests;
