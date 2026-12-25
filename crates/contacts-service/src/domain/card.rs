//! What a vCard means to the app: its name, addresses (the preferred one
//! first by `PREF=n` in vCard 4, `TYPE=pref` in vCard 3, else the first),
//! whether it is a group card, and an edit applied to it.

use super::vcard::{Card, Prop};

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

/// The address a group sends to.
pub fn preferred_email(c: &Card) -> Option<String> {
    c.all("EMAIL")
        .filter(|p| !p.text().trim().is_empty())
        .enumerate()
        .min_by_key(|(i, p)| (rank(p), *i))
        .map(|(_, p)| p.text().trim().to_string())
}

mod edit;
mod fields;
mod merge;

pub use edit::{apply, new_card};
pub use fields::{
    Name, addresses, anniversary, emails, impps, name, nickname, org, phones, related, urls,
};

#[cfg(test)]
mod tests;
