//! A card's fields as the app shows them; an edit is compared with these,
//! so what the user left alone stays as the card has it.

use spectra_contacts_core::model::Labeled;

use crate::domain::vcard::{Card, Prop};

/// `N`, or a card with `FN` only (no parts): that name as the given one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Name {
    pub prefix: String,
    pub given: String,
    pub middle: String,
    pub family: String,
    pub suffix: String,
}

fn parts_of(p: &Prop) -> Vec<String> {
    Card {
        props: vec![p.clone()],
    }
    .parts(&p.name)
}

pub fn name(c: &Card) -> Name {
    let n = c.parts("N");
    let part = |k: usize| n.get(k).map_or_else(String::new, |s| s.trim().into());
    let name = Name {
        family: part(0),
        given: part(1),
        middle: part(2),
        prefix: part(3),
        suffix: part(4),
    };
    if name != Name::default() {
        return name;
    }
    let full = c.text("FN").unwrap_or_default().trim().to_string();
    let given = if full == org(c).0 {
        String::new()
    } else {
        full
    };
    Name { given, ..name }
}

pub fn nickname(c: &Card) -> String {
    c.list("NICKNAME").join(", ")
}

/// The company, and its units as one line.
pub fn org(c: &Card) -> (String, String) {
    let p = c.parts("ORG");
    let first = p.first().map_or_else(String::new, |s| s.trim().into());
    let rest: Vec<&str> = p
        .iter()
        .skip(1)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    (first, rest.join(", "))
}

/// `ANNIVERSARY` (vCard 4), or vCard 3's `X-ANNIVERSARY`.
pub fn anniversary(c: &Card) -> String {
    c.text("ANNIVERSARY")
        .or_else(|| c.text("X-ANNIVERSARY"))
        .unwrap_or_default()
}

/// Apple's label of a grouped line (`item1.X-ABLabel:_$!<Other>!$_`).
pub(super) fn ab_label(c: &Card, p: &Prop) -> Option<String> {
    let g = p.group.as_deref()?;
    let l = c
        .all("X-ABLABEL")
        .find(|l| l.group.as_deref() == Some(g))?
        .text();
    let l = l.strip_prefix("_$!<").unwrap_or(&l);
    let l = l.strip_suffix(">!$_").unwrap_or(l).trim().to_lowercase();
    (!l.is_empty()).then_some(l)
}

fn labeled(c: &Card, p: &Prop) -> Labeled {
    let mut pref = !p.param("PREF").is_empty();
    let mut kinds = Vec::new();
    for t in p.param("TYPE") {
        let t = t.trim().to_lowercase();
        if t == "pref" {
            pref = true;
        } else if !t.is_empty() {
            kinds.push(t);
        }
    }
    if let Some(l) = ab_label(c, p).filter(|l| !kinds.contains(l)) {
        kinds.push(l);
    }
    let mut out = Labeled {
        value: p.text().trim().to_string(),
        kinds,
        pref,
        ..Default::default()
    };
    match p.name.as_str() {
        "TEL" => {
            if let Some(n) = out.value.strip_prefix("tel:") {
                out.value = n.into();
            }
        }
        "ADR" => {
            out.parts = parts_of(p);
            out.parts.resize(7, String::new());
            out.value = one_line(&out.parts);
        }
        _ => {}
    }
    out
}

/// A postal address as one line ("street, city, …").
pub(super) fn one_line(parts: &[String]) -> String {
    parts
        .iter()
        .map(|s| s.trim().replace('\n', ", "))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The lines of `name` the app shows, with where each is on the card.
pub(super) fn lines(c: &Card, name: &str) -> Vec<(usize, Labeled)> {
    c.props
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name == name)
        .map(|(at, p)| (at, labeled(c, p)))
        // A related link to another card is no name to show or type.
        .filter(|(_, l)| !l.value.is_empty() && !(name == "RELATED" && l.value.contains("urn:")))
        .enumerate()
        .map(|(src, (at, mut l))| {
            l.src = u32::try_from(src).ok();
            (at, l)
        })
        .collect()
}

fn list(c: &Card, name: &str) -> Vec<Labeled> {
    lines(c, name).into_iter().map(|(_, l)| l).collect()
}

pub fn emails(c: &Card) -> Vec<Labeled> {
    list(c, "EMAIL")
}

pub fn phones(c: &Card) -> Vec<Labeled> {
    list(c, "TEL")
}

pub fn addresses(c: &Card) -> Vec<Labeled> {
    list(c, "ADR")
}

pub fn urls(c: &Card) -> Vec<Labeled> {
    list(c, "URL")
}

pub fn impps(c: &Card) -> Vec<Labeled> {
    list(c, "IMPP")
}

pub fn related(c: &Card) -> Vec<Labeled> {
    list(c, "RELATED")
}
