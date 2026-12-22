//! What a vCard means to the app: its name, addresses (the preferred one
//! first by `PREF=n` in vCard 4, `TYPE=pref` in vCard 3, else the first),
//! whether it is a group card, and an edit applied to it.

use spectra_contacts_core::model::{ContactInput, Labeled};

use super::vcard::{Card, Prop, escape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Person,
    /// vCard 4 `KIND:group` or Apple's `X-ADDRESSBOOKSERVER-KIND:group`.
    Group,
}

pub fn kind(c: &Card) -> Kind {
    let g = |n| c.text(n).is_some_and(|k| k.eq_ignore_ascii_case("group"));
    if g("KIND") || g("X-ADDRESSBOOKSERVER-KIND") {
        Kind::Group
    } else {
        Kind::Person
    }
}

/// A group card's members: UIDs (`urn:uuid:` dropped), or `mailto:` ones.
pub fn members(c: &Card) -> Vec<String> {
    c.props
        .iter()
        .filter(|p| p.name == "MEMBER" || p.name == "X-ADDRESSBOOKSERVER-MEMBER")
        .map(|p| {
            let v = p.text();
            let v = v.trim();
            v.strip_prefix("urn:uuid:").unwrap_or(v).to_string()
        })
        .filter(|v| !v.is_empty())
        .collect()
}

pub fn display_name(c: &Card) -> String {
    if let Some(f) = c.text("FN").filter(|f| !f.trim().is_empty()) {
        return f.trim().to_string();
    }
    let n = c.parts("N");
    let given = n.get(1).map_or("", |s| s.trim());
    let family = n.first().map_or("", |s| s.trim());
    let joined = [given, family]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if !joined.is_empty() {
        return joined;
    }
    if let Some(o) = c.parts("ORG").into_iter().find(|o| !o.trim().is_empty()) {
        return o.trim().to_string();
    }
    preferred_email(c).unwrap_or_default()
}

fn labeled(p: &Prop) -> Labeled {
    let mut pref = false;
    let mut kinds = Vec::new();
    for t in p.param("TYPE") {
        let t = t.to_ascii_lowercase();
        if t == "pref" {
            pref = true;
        } else if !t.is_empty() {
            kinds.push(t);
        }
    }
    if !p.param("PREF").is_empty() {
        pref = true;
    }
    Labeled {
        value: p.text().trim().to_string(),
        kinds,
        pref,
    }
}

fn rank(p: &Prop) -> u32 {
    if let Some(n) = p.param("PREF").first().and_then(|n| n.parse().ok()) {
        return n;
    }
    if p.param("TYPE")
        .iter()
        .any(|t| t.eq_ignore_ascii_case("pref"))
    {
        return 100;
    }
    u32::MAX
}

fn list(c: &Card, name: &str) -> Vec<Labeled> {
    c.all(name)
        .map(labeled)
        .filter(|l| !l.value.is_empty())
        .collect()
}

pub fn emails(c: &Card) -> Vec<Labeled> {
    list(c, "EMAIL")
}

pub fn phones(c: &Card) -> Vec<Labeled> {
    list(c, "TEL")
}

/// Postal addresses as one line each ("street, city, …").
pub fn addresses(c: &Card) -> Vec<Labeled> {
    c.all("ADR")
        .map(|p| {
            let mut l = labeled(p);
            l.value = super::vcard::Card {
                props: vec![p.clone()],
            }
            .parts("ADR")
            .into_iter()
            .map(|s| s.trim().replace('\n', ", "))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
            l
        })
        .filter(|l| !l.value.is_empty())
        .collect()
}

/// The address a group sends to.
pub fn preferred_email(c: &Card) -> Option<String> {
    c.all("EMAIL")
        .filter(|p| !p.text().trim().is_empty())
        .enumerate()
        .min_by_key(|(i, p)| (rank(p), *i))
        .map(|(_, p)| p.text().trim().to_string())
}

fn props(name: &str, v4: bool, items: &[Labeled]) -> Vec<Prop> {
    let mut pref = 0;
    items
        .iter()
        .filter(|l| !l.value.trim().is_empty())
        .map(|l| {
            let mut p = Prop::new(name, escape(l.value.trim()));
            let mut types: Vec<String> = l.kinds.clone();
            if l.pref {
                if v4 {
                    pref += 1;
                    p.params.push(("PREF".into(), vec![pref.to_string()]));
                } else {
                    types.push("pref".into());
                }
            }
            if !types.is_empty() {
                p.params.insert(0, ("TYPE".into(), types));
            }
            p
        })
        .collect()
}

fn set_or_remove(c: &mut Card, name: &str, v: &str) {
    if v.trim().is_empty() {
        c.remove(name);
    } else {
        c.set_text(name, v.trim());
    }
}

/// An edit: the fields the app shows are replaced; the rest (photo,
/// categories, unknown properties) stays.
pub fn apply(c: &mut Card, i: &ContactInput) {
    let v4 = c.version().starts_with('4');
    let n = c.parts("N");
    let keep = |k: usize| n.get(k).cloned().unwrap_or_default();
    c.set_parts(
        "N",
        &[
            i.family.trim().into(),
            i.given.trim().into(),
            keep(2),
            keep(3),
            keep(4),
        ],
    );
    let fn_ = [i.given.trim(), i.family.trim()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    let fn_ = if fn_.is_empty() {
        i.org.trim().to_string()
    } else {
        fn_
    };
    c.set_text("FN", &fn_);
    if i.org.trim().is_empty() {
        c.remove("ORG");
    } else {
        c.set_text("ORG", i.org.trim());
    }
    set_or_remove(c, "TITLE", &i.title);
    set_or_remove(c, "BDAY", &i.birthday);
    set_or_remove(c, "NOTE", &i.note);
    for (name, items) in [("EMAIL", &i.emails), ("TEL", &i.phones)] {
        c.remove(name);
        c.props.extend(props(name, v4, items));
    }
    c.remove("ADR");
    for mut p in props("ADR", v4, &i.addresses) {
        p.value = format!(";;{};;;;", p.value);
        c.props.push(p);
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
