//! An edit applied to a card: only what differs from the card as shown is
//! written, and a changed line keeps its group and other parameters.

use spectra_contacts_core::model::ContactInput;

use super::fields::{self, Name};
use super::merge::merge;
use crate::domain::vcard::{Card, escape};

fn full(n: &Name) -> String {
    join(&[&n.prefix, &n.given, &n.middle, &n.family, &n.suffix])
}

fn join(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `new` (trimmed; None: not asked) for `old`: the value to write, if any.
fn changed(old: &str, new: Option<&str>) -> Option<String> {
    new.map(str::trim)
        .filter(|n| *n != old.trim())
        .map(String::from)
}

/// Replaces the first `name` with the raw `value`; empty drops that line.
fn put(c: &mut Card, name: &str, value: String) {
    if !value.is_empty() {
        c.set_raw(name, value);
    } else if let Some(at) = c.props.iter().position(|p| p.name == name) {
        c.props.remove(at);
    }
}

fn text(c: &mut Card, name: &str, new: Option<&str>) {
    if let Some(v) = changed(&c.text(name).unwrap_or_default(), new) {
        put(c, name, escape(&v));
    }
}

fn names(c: &mut Card, i: &ContactInput) {
    let old = fields::name(c);
    let pick = |new: &Option<String>, old: &str| new.as_deref().map_or(old, str::trim).to_string();
    let new = Name {
        prefix: pick(&i.prefix, &old.prefix),
        given: i.given.trim().into(),
        middle: pick(&i.middle, &old.middle),
        family: i.family.trim().into(),
        suffix: pick(&i.suffix, &old.suffix),
    };
    if let Some(v) = changed(&fields::nickname(c), i.nickname.as_deref()) {
        let list: Vec<String> = v
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(escape)
            .collect();
        put(c, "NICKNAME", list.join(","));
    }
    let (org, dept) = fields::org(c);
    let new_org = changed(&org, Some(&i.org));
    let new_dept = changed(&dept, i.department.as_deref());
    let fn_ = c.text("FN").unwrap_or_default().trim().to_string();
    if new_org.is_some() || new_dept.is_some() {
        let mut parts = c.parts("ORG");
        parts.resize(parts.len().max(1), String::new());
        parts[0] = i.org.trim().into();
        if let Some(d) = new_dept {
            parts.truncate(1);
            if !d.is_empty() {
                parts.push(d);
            }
        }
        if parts.iter().all(|p| p.is_empty()) {
            c.remove("ORG");
        } else {
            c.set_parts("ORG", &parts);
        }
    }
    let unnamed = full(&new).is_empty();
    // A company's card is named after the company.
    let company = unnamed && new_org.is_some() && fn_ == org;
    if new == old && !company && !fn_.is_empty() {
        return;
    }
    if new != old {
        c.set_parts(
            "N",
            &[
                new.family.clone(),
                new.given.clone(),
                new.middle.clone(),
                new.prefix.clone(),
                new.suffix.clone(),
            ],
        );
    }
    let short = join(&[&new.given, &new.family]);
    // A name shown with more than given and family keeps being shown so.
    let plain = join(&[&old.given, &old.family]);
    let was_full = full(&old) != plain && fn_ != plain;
    let shown = if unnamed {
        [i.org.trim().to_string(), fields::nickname(c)]
            .into_iter()
            .chain(i.emails.iter().map(|e| e.value.trim().to_string()))
            .find(|s| !s.is_empty())
            .unwrap_or_default()
    } else if was_full || fn_.is_empty() && c.first("FN").is_none() {
        full(&new)
    } else {
        short
    };
    c.set_text("FN", &shown);
}

/// An edit: what the user changed is written; the rest (photo, categories,
/// unknown properties, parameters) stays.
pub fn apply(c: &mut Card, i: &ContactInput) {
    names(c, i);
    text(c, "TITLE", Some(&i.title));
    text(c, "ROLE", i.role.as_deref());
    text(c, "BDAY", Some(&i.birthday));
    text(c, "NOTE", Some(&i.note));
    if let Some(v) = changed(&fields::anniversary(c), i.anniversary.as_deref()) {
        let name = if c.first("ANNIVERSARY").is_some() {
            "ANNIVERSARY"
        } else if c.first("X-ANNIVERSARY").is_some() || !c.version().starts_with('4') {
            "X-ANNIVERSARY"
        } else {
            "ANNIVERSARY"
        };
        put(c, name, escape(&v));
    }
    merge(c, "EMAIL", &i.emails);
    merge(c, "TEL", &i.phones);
    merge(c, "ADR", &i.addresses);
    for (name, items) in [
        ("URL", &i.urls),
        ("IMPP", &i.impps),
        ("RELATED", &i.related),
    ] {
        if let Some(items) = items {
            merge(c, name, items);
        }
    }
}

/// A new contact (vCard 4, as Nextcloud and radicale take it).
pub fn new_card(uid: &str, i: &ContactInput) -> Card {
    let mut c = Card::new(uid, "4.0");
    c.set_raw("PRODID", "-//Spectra//Contacts//EN".into());
    apply(&mut c, i);
    c
}

#[cfg(test)]
mod tests;
