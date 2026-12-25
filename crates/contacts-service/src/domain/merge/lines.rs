//! The kept card's lines after a merge. Single values come from one card
//! (chosen, else the first that has one), lists are the union with each
//! value once, everything else is carried over in the kept card's version.

use spectra_contacts_core::model::{MergeChoices, MergeField, MergeItem, MergeOption};

use super::Entry;
use crate::domain::card;
use crate::domain::duplicates::same_phone;
use crate::domain::index::fold;
use crate::domain::vcard::{Card, Prop};

/// (key, label, the properties that make it up).
const SINGLE: &[(&str, &str, &[&str])] = &[
    ("name", "Name", &["FN", "N"]),
    ("nickname", "Nickname", &["NICKNAME"]),
    ("org", "Company", &["ORG"]),
    ("title", "Job title", &["TITLE"]),
    ("role", "Role", &["ROLE"]),
    ("birthday", "Birthday", &["BDAY"]),
    (
        "anniversary",
        "Anniversary",
        &["ANNIVERSARY", "X-ANNIVERSARY"],
    ),
    ("gender", "Gender", &["GENDER"]),
    ("photo", "Picture", &["PHOTO"]),
];

/// The lists the dialog shows, each value one it can leave out.
const SHOWN: &[(&str, &str)] = &[
    ("EMAIL", "Email"),
    ("TEL", "Phone"),
    ("ADR", "Address"),
    ("URL", "Website"),
    ("IMPP", "Chat"),
    ("RELATED", "Related"),
];

pub(super) struct Merged {
    pub card: Card,
    pub fields: Vec<MergeField>,
    pub items: Vec<MergeItem>,
}

fn is_single(name: &str) -> bool {
    SINGLE.iter().any(|(_, _, n)| n.contains(&name))
}

/// A line that goes with another of its group (Apple's labels).
fn companion(p: &Prop) -> bool {
    p.group.is_some() && p.name.starts_with("X-AB")
}

fn preferred(p: &Prop) -> bool {
    !p.param("PREF").is_empty()
        || p.param("TYPE")
            .iter()
            .any(|t| t.eq_ignore_ascii_case("pref"))
}

fn without_pref(p: &mut Prop) {
    p.params.retain(|(n, _)| n != "PREF");
    for (n, v) in &mut p.params {
        if n == "TYPE" {
            v.retain(|t| !t.eq_ignore_ascii_case("pref"));
        }
    }
    p.params.retain(|(_, v)| !v.is_empty());
}

/// A line of a vCard 3 card written for 4, or the other way round.
fn convert(mut p: Prop, to_v4: bool) -> Prop {
    if preferred(&p) {
        without_pref(&mut p);
        if to_v4 {
            p.params.push(("PREF".into(), vec!["1".into()]));
        } else {
            p.params.push(("TYPE".into(), vec!["pref".into()]));
        }
    }
    if p.name == "PHOTO" {
        let inline = !p.param("ENCODING").is_empty();
        if to_v4 && inline {
            let kind = p
                .param("TYPE")
                .first()
                .map_or("jpeg".into(), |t| t.to_ascii_lowercase());
            p.value = format!("data:image/{kind};base64,{}", p.value);
            p.params.clear();
        } else if !to_v4 && !inline {
            let data = p
                .value
                .strip_prefix("data:image/")
                .and_then(|v| v.split_once(";base64,"));
            if let Some((kind, data)) = data {
                let kind = kind.to_ascii_uppercase();
                p.value = data.to_string();
                p.params = vec![
                    ("ENCODING".into(), vec!["b".into()]),
                    ("TYPE".into(), vec![kind]),
                ];
            }
        }
    }
    p
}

fn text_of(name: &str, p: &Prop) -> String {
    let t = p.text();
    match name {
        "ADR" => crate::domain::vcard::Card {
            props: vec![p.clone()],
        }
        .parts("ADR")
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join(", "),
        "TEL" => t.trim().trim_start_matches("tel:").to_string(),
        _ => t.trim().to_string(),
    }
}

fn same(a: &Prop, b: &Prop) -> bool {
    if a.name != b.name {
        return false;
    }
    let (x, y) = (text_of(&a.name, a), text_of(&b.name, b));
    match a.name.as_str() {
        "EMAIL" => x.eq_ignore_ascii_case(&y),
        "TEL" => x == y || same_phone(&x, &y),
        "ADR" => fold(&x) == fold(&y),
        _ => x == y,
    }
}

/// What a card says for one single value; empty when nothing.
fn value(e: &Entry, key: &str, names: &[&str]) -> String {
    let lines: Vec<&Prop> = e
        .card
        .props
        .iter()
        .filter(|p| names.contains(&p.name.as_str()) && !p.value.replace(';', "").trim().is_empty())
        .collect();
    let Some(first) = lines.first() else {
        return String::new();
    };
    match key {
        "name" => card::display_name(&e.card),
        "org" => e
            .card
            .parts("ORG")
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" · "),
        "photo" => first.value.clone(),
        _ => first.text().trim().to_string(),
    }
}

fn singles(from: &[&Entry], choices: &MergeChoices, out: &mut Card) -> Vec<MergeField> {
    let mut fields = Vec::new();
    let v4 = out.version().starts_with('4');
    for (key, label, names) in SINGLE {
        let has: Vec<(&Entry, String)> = from
            .iter()
            .map(|e| (*e, value(e, key, names)))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        let Some(first) = has.first() else { continue };
        let taken = choices
            .fields
            .get(*key)
            .and_then(|id| has.iter().find(|(e, _)| e.id == *id))
            .unwrap_or(first)
            .0;
        if taken.id != from[0].id {
            out.props.retain(|p| !names.contains(&p.name.as_str()));
            let to = taken.card.props.iter();
            out.props.extend(
                to.filter(|p| names.contains(&p.name.as_str()))
                    .map(|p| convert(p.clone(), v4)),
            );
        }
        let mut options: Vec<(String, MergeOption)> = Vec::new();
        for (e, v) in &has {
            if options.iter().any(|(seen, _)| seen == v) {
                continue;
            }
            let shown = if *key == "photo" {
                e.photo.clone().unwrap_or_default()
            } else {
                v.clone()
            };
            let option = MergeOption {
                from: e.id.clone(),
                value: shown,
            };
            options.push((v.clone(), option));
        }
        if options.len() > 1 {
            let mine = has.iter().find(|(e, _)| e.id == taken.id).map(|(_, v)| v);
            fields.push(MergeField {
                key: (*key).into(),
                label: (*label).into(),
                chosen: options
                    .iter()
                    .find(|(v, _)| Some(v) == mine)
                    .map_or_else(String::new, |(_, o)| o.from.clone()),
                options: options.into_iter().map(|(_, o)| o).collect(),
            });
        }
    }
    fields
}

/// One list line and the lines that go with it.
struct Line {
    prop: Prop,
    with: Vec<Prop>,
    from: Vec<String>,
}

fn lists(from: &[&Entry], v4: bool) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for (n, e) in from.iter().enumerate() {
        let props = &e.card.props;
        for p in props {
            let skip = ["VERSION", "UID", "REV", "PRODID", "NOTE", "CATEGORIES"];
            if skip.contains(&p.name.as_str()) || is_single(&p.name) || companion(p) {
                continue;
            }
            if n > 0
                && let Some(l) = out.iter_mut().find(|l| same(&l.prop, p))
            {
                if !l.from.contains(&e.id) {
                    l.from.push(e.id.clone());
                }
                continue;
            }
            let mut with: Vec<Prop> = props
                .iter()
                .filter(|c| companion(c) && c.group == p.group)
                .cloned()
                .collect();
            let mut prop = p.clone();
            if n > 0 {
                // Its group's name may be taken on the kept card.
                let group = p.group.as_ref().map(|g| format!("m{n}{g}"));
                prop.group.clone_from(&group);
                with.iter_mut().for_each(|c| c.group.clone_from(&group));
                prop = convert(prop, v4);
                if out
                    .iter()
                    .any(|l| l.prop.name == p.name && preferred(&l.prop))
                {
                    without_pref(&mut prop);
                }
            }
            out.push(Line {
                prop,
                with,
                from: vec![e.id.clone()],
            });
        }
    }
    out
}

/// The merged card of `from` (the kept one first) and what the dialog shows.
pub(super) fn merge(from: &[&Entry], choices: &MergeChoices) -> Merged {
    let mut card = from[0].card.clone();
    let v4 = card.version().starts_with('4');
    let fields = singles(from, choices, &mut card);
    let mut items = Vec::new();
    card.props
        .retain(|p| p.name == "VERSION" || p.name == "UID" || is_single(&p.name));
    if card.uid().is_empty()
        && let Some(u) = from.iter().map(|e| e.card.uid()).find(|u| !u.is_empty())
    {
        card.set_text("UID", &u);
    }
    for l in lists(from, v4) {
        let name = l.prop.name.as_str();
        if let Some((_, label)) = SHOWN.iter().find(|(n, _)| *n == name) {
            let value = text_of(name, &l.prop);
            let key = format!("{name}:{}", value.to_lowercase());
            let dropped = choices.drop.contains(&key);
            items.push(MergeItem {
                key,
                label: (*label).into(),
                value,
                from: l.from,
            });
            if dropped {
                continue;
            }
        }
        card.props.push(l.prop);
        card.props.extend(l.with);
    }
    let mut notes: Vec<String> = Vec::new();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for e in from {
        let note = e.card.text("NOTE").unwrap_or_default();
        if !note.trim().is_empty() && !notes.contains(&note) {
            notes.push(note);
        }
        for g in e.card.list("CATEGORIES") {
            match groups.iter_mut().find(|(n, _)| *n == g) {
                Some((_, ids)) => ids.push(e.id.clone()),
                None => groups.push((g, vec![e.id.clone()])),
            }
        }
    }
    if !notes.is_empty() {
        card.set_text("NOTE", &notes.join("\n\n"));
    }
    let mut kept = Vec::new();
    for (name, ids) in groups {
        let key = format!("CATEGORIES:{name}");
        if !choices.drop.contains(&key) {
            kept.push(name.clone());
        }
        items.push(MergeItem {
            key,
            label: "Group".into(),
            value: name,
            from: ids,
        });
    }
    card.set_list("CATEGORIES", &kept);
    Merged {
        card,
        fields,
        items,
    }
}
