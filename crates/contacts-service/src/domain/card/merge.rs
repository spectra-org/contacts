//! A card's repeated lines (addresses, numbers, …) becoming what the edit
//! has, each changed one keeping its group and other parameters.

use spectra_contacts_core::model::Labeled;

use super::fields::{ab_label, lines};
use crate::domain::vcard::{Card, Prop, escape};

fn kinds_of(l: &Labeled) -> Vec<String> {
    let mut k: Vec<String> = l
        .kinds
        .iter()
        .map(|k| k.trim().to_lowercase())
        .filter(|k| !k.is_empty() && k != "pref")
        .collect();
    k.sort();
    k.dedup();
    k
}

/// The `TYPE` and preference parameters of a line that is new or relabelled.
fn label(p: &mut Prop, v4: bool, l: &Labeled) {
    let old_pref = p.params.iter().find(|(n, _)| n == "PREF").cloned();
    p.params.retain(|(n, _)| n != "TYPE" && n != "PREF");
    let mut types: Vec<String> = l
        .kinds
        .iter()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty() && !k.eq_ignore_ascii_case("pref"))
        .collect();
    if l.pref {
        if v4 {
            p.params
                .push(old_pref.unwrap_or(("PREF".into(), vec!["1".into()])));
        } else {
            types.push("pref".into());
        }
    }
    if !types.is_empty() {
        p.params.insert(0, ("TYPE".into(), types));
    }
}

/// Whether the user left the value as shown.
fn same_value(shown: &Labeled, new: &Labeled) -> bool {
    if !new.parts.is_empty() {
        let trim = |p: &[String]| {
            let mut v: Vec<String> = p.iter().map(|s| s.trim().into()).collect();
            v.resize(7, String::new());
            v
        };
        return trim(&new.parts) == trim(&shown.parts);
    }
    shown.value == new.value.trim()
}

fn set_value(p: &mut Prop, l: &Labeled) {
    let v = l.value.trim();
    p.value = match p.name.as_str() {
        "ADR" => {
            // A ready-made label would show the old address.
            p.params.retain(|(n, _)| n != "LABEL");
            let mut parts = l.parts.clone();
            if parts.is_empty() {
                parts = vec![String::new(), String::new(), v.into()];
            }
            parts.resize(7, String::new());
            let parts: Vec<String> = parts.iter().map(|s| escape(s.trim())).collect();
            parts.join(";")
        }
        "TEL" if p.param("VALUE").contains(&"uri") => format!("tel:{v}"),
        // URIs are not text-escaped.
        "URL" | "IMPP" => v.replace(['\r', '\n'], ""),
        _ => escape(v),
    };
}

fn empty(l: &Labeled) -> bool {
    l.value.trim().is_empty() && l.parts.iter().all(|p| p.trim().is_empty())
}

/// The `name` lines become `items`, in place.
pub(super) fn merge(c: &mut Card, name: &str, items: &[Labeled]) {
    let v4 = c.version().starts_with('4');
    let old = lines(c, name);
    let items: Vec<&Labeled> = items.iter().filter(|l| !empty(l)).collect();
    let mut used = vec![false; old.len()];
    // By the line it came from, else by its value.
    let from: Vec<Option<usize>> = items
        .iter()
        .map(|l| {
            let at = l
                .src
                .map(|s| s as usize)
                .filter(|&s| s < old.len() && !used[s])
                .or_else(|| (0..old.len()).find(|&k| !used[k] && same_value(&old[k].1, l)));
            if let Some(k) = at {
                used[k] = true;
            }
            at
        })
        .collect();
    let mut lost_labels = Vec::new();
    let new: Vec<Prop> = items
        .iter()
        .zip(&from)
        .map(|(l, at)| {
            let Some((at, shown)) = at.map(|k| &old[k]) else {
                let mut p = Prop::new(name, String::new());
                if name == "RELATED" {
                    p.params.push(("VALUE".into(), vec!["text".into()]));
                }
                set_value(&mut p, l);
                label(&mut p, v4, l);
                if name == "RELATED" {
                    p.params.sort_by_key(|(n, _)| n != "TYPE");
                }
                return p;
            };
            let mut p = c.props[*at].clone();
            if !same_value(shown, l) {
                set_value(&mut p, l);
            }
            if kinds_of(shown) != kinds_of(l) || shown.pref != l.pref {
                if ab_label(c, &p).is_some() {
                    lost_labels.extend(p.group.clone());
                }
                label(&mut p, v4, l);
            }
            p
        })
        .collect();
    // Removed lines take their labels along.
    for (k, (at, _)) in old.iter().enumerate() {
        if !used[k] {
            lost_labels.extend(c.props[*at].group.clone());
        }
    }
    let mut new = new.into_iter();
    let mut out = Vec::with_capacity(c.props.len());
    let last = old.last().map(|(at, _)| *at);
    for (at, p) in std::mem::take(&mut c.props).into_iter().enumerate() {
        if old.iter().any(|(o, _)| *o == at) {
            out.extend(new.next());
        } else {
            out.push(p);
        }
        if Some(at) == last {
            out.extend(new.by_ref());
        }
    }
    out.extend(new);
    out.retain(|p| {
        p.name != "X-ABLABEL" || !p.group.as_ref().is_some_and(|g| lost_labels.contains(g))
    });
    c.props = out;
}
