//! One address more or less on a contact (C3: Mail's Add to existing and
//! its Undo). Pure: the service sends the write. Every other property of
//! the card stays as it came.

use super::card::{self, Kind};
use super::groups::edit::{Refused, Write};
use super::index::Index;
use super::vcard::{Prop, escape};

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn plausible(address: &str) -> bool {
    let a = address.trim();
    a.contains('@') && !a.contains(char::is_whitespace) && a.len() <= 320
}

/// `address` as one more `EMAIL`; `None` when the contact has it already.
pub fn add(ix: &Index, id: &str, address: &str) -> Result<Option<Write>, Refused> {
    let e = ix.get(id).ok_or("not_found")?;
    if !plausible(address) {
        return Err("bad_request");
    }
    if !e.writable || card::kind(&e.card) == Kind::Group {
        return Err("read_only");
    }
    if card::emails(&e.card)
        .iter()
        .any(|l| same(&l.value, address))
    {
        return Ok(None);
    }
    let mut c = e.card.clone();
    let mut p = Prop::new("EMAIL", escape(address.trim()));
    if !c.version().starts_with('4') {
        p.params.push(("TYPE".into(), vec!["INTERNET".into()]));
    }
    // After the card's last address, so the order the user sees stays.
    let at = c
        .props
        .iter()
        .rposition(|p| p.name == "EMAIL")
        .map_or(c.props.len(), |i| i + 1);
    c.props.insert(at, p);
    Ok(Some(Write::Put {
        id: Some(e.id.clone()),
        book: e.book.clone(),
        card: c,
        etag: e.etag.clone(),
    }))
}

/// `address` off the contact; `None` when it has none such.
pub fn remove(ix: &Index, id: &str, address: &str) -> Result<Option<Write>, Refused> {
    let e = ix.get(id).ok_or("not_found")?;
    if !e.writable || card::kind(&e.card) == Kind::Group {
        return Err("read_only");
    }
    let mut c = e.card.clone();
    let before = c.props.len();
    c.props
        .retain(|p| !(p.name == "EMAIL" && same(&p.text(), address)));
    if c.props.len() == before {
        return Ok(None);
    }
    Ok(Some(Write::Put {
        id: Some(e.id.clone()),
        book: e.book.clone(),
        card: c,
        etag: e.etag.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::index::tests::fixture;

    fn card_of(w: Option<Write>) -> crate::domain::vcard::Card {
        match w {
            Some(Write::Put { card, etag, .. }) => {
                assert!(etag.is_some(), "written over its ETag");
                card
            }
            w => panic!("{w:?}"),
        }
    }

    #[test]
    fn adds_once_and_removes_again() {
        let ix = fixture();
        let id = "nc/contacts/ben.vcf";
        let c = card_of(add(&ix, id, " ben@new.example ").unwrap());
        let mails: Vec<String> = card::emails(&c).into_iter().map(|l| l.value).collect();
        assert_eq!(mails, ["ben@example.org", "ben@new.example"]);
        assert_eq!(c.text("ORG").as_deref(), Some("Acme"), "the rest stays");
        assert!(add(&ix, id, "BEN@example.org").unwrap().is_none(), "has it");
        assert_eq!(add(&ix, id, "not an address"), Err("bad_request"));
        assert_eq!(add(&ix, "nc/contacts/none.vcf", "a@b.c"), Err("not_found"));
        let c = card_of(remove(&ix, "nc/contacts/ana.vcf", "ANA@home.example").unwrap());
        let mails: Vec<String> = card::emails(&c).into_iter().map(|l| l.value).collect();
        assert_eq!(mails, ["ana@work.example"]);
        assert!(remove(&ix, id, "x@y.z").unwrap().is_none());
    }

    #[test]
    fn a_read_only_book_is_refused() {
        let mut ix = fixture();
        ix.entries.iter_mut().for_each(|e| e.writable = false);
        assert_eq!(add(&ix, "nc/contacts/ben.vcf", "b@x.y"), Err("read_only"));
        assert_eq!(
            remove(&ix, "nc/contacts/ben.vcf", "ben@example.org"),
            Err("read_only")
        );
    }
}
