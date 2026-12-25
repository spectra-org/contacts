use std::collections::BTreeMap;

use spectra_contacts_core::model::MergeChoices;

use super::*;
use crate::domain::index::tests::entry;

fn index() -> Index {
    Index::new(vec![
        entry(
            "a/one",
            "maya.vcf",
            "VERSION:3.0\r\nUID:maya\r\nFN:Maya Lindqvist\r\nN:Lindqvist;Maya;;;\r\nTITLE:Designer\r\n\
             EMAIL;TYPE=HOME,pref:maya@example.net\r\nTEL:+46 70 555 01 93\r\nNOTE:Tea.\r\n\
             BDAY:1990-03-14\r\nORG:Northwind\r\nCATEGORIES:Family\r\nX-MINE:kept\r\nREV:2026-01-01\r\n",
        ),
        entry(
            "b/two",
            "m2.vcf",
            "VERSION:4.0\r\nUID:m2\r\nFN:Maya L.\r\nTITLE:Lead\r\nEMAIL:MAYA@example.net\r\n\
             item1.EMAIL;PREF=1:maya@work.example\r\nitem1.X-ABLABEL:Office\r\nTEL:070-555 01 93\r\n\
             NOTE:Peanuts.\r\nCATEGORIES:Design,Family\r\nX-THEIRS:also\r\n\
             PHOTO:data:image/jpeg;base64,AAAA\r\n",
        ),
        entry(
            "b/two",
            "team.vcf",
            "VERSION:4.0\r\nUID:team\r\nKIND:group\r\nFN:Team\r\nMEMBER:urn:uuid:m2\r\n\
             MEMBER:urn:uuid:maya\r\nMEMBER:urn:uuid:x\r\n",
        ),
    ])
}

fn ids() -> Vec<String> {
    vec!["b/two/m2.vcf".into(), "a/one/maya.vcf".into()]
}

#[test]
fn the_fuller_card_stays_and_only_differences_are_asked() {
    let p = preview(&index(), &ids()).unwrap();
    assert_eq!(p.keep, "a/one/maya.vcf");
    assert_eq!(p.name, "Maya Lindqvist");
    let keys: Vec<&str> = p.fields.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, ["name", "title"]);
    assert!(p.fields.iter().all(|f| f.chosen == p.keep));
    let values: Vec<&str> = p.items.iter().map(|i| i.value.as_str()).collect();
    assert_eq!(
        values,
        [
            "maya@example.net",
            "+46 70 555 01 93",
            "maya@work.example",
            "Family",
            "Design"
        ]
    );
    assert_eq!(p.items[0].from, ["a/one/maya.vcf", "b/two/m2.vcf"]);
}

#[test]
fn nothing_is_lost_and_the_kept_card_keeps_its_form() {
    let w = plan(&index(), &ids(), &MergeChoices::default()).unwrap();
    let Write::Put { id, card, etag, .. } = &w[0] else {
        panic!("the kept card is written first")
    };
    assert_eq!(id.as_deref(), Some("a/one/maya.vcf"));
    assert!(etag.is_some());
    let t = card.write().replace("\r\n ", "");
    for want in [
        "UID:maya",
        "TITLE:Designer",
        "BDAY:1990-03-14",
        "NOTE:Tea.\\n\\nPeanuts.",
        "CATEGORIES:Family,Design",
        "X-MINE:kept",
        "X-THEIRS:also",
        "PHOTO;ENCODING=b;TYPE=JPEG:AAAA",
        "m1item1.EMAIL:maya@work.example",
        "m1item1.X-ABLABEL:Office",
    ] {
        assert!(t.contains(want), "{want} in {t}");
    }
    assert_eq!(t.matches("EMAIL").count(), 2, "once each: {t}");
    assert_eq!(t.matches("TEL").count(), 1);
    assert!(!t.contains("REV"));
}

#[test]
fn group_cards_follow_and_the_other_card_goes_last() {
    let w = plan(&index(), &ids(), &MergeChoices::default()).unwrap();
    assert_eq!(w.len(), 3);
    let Write::Put { card, .. } = &w[1] else {
        panic!("the group card")
    };
    assert_eq!(card::members(card), ["maya", "x"]);
    assert!(matches!(&w[2], Write::Delete { id, etag } if id == "b/two/m2.vcf" && etag.is_some()));
}

#[test]
fn choices_pick_values_and_leave_items_out() {
    let p = preview(&index(), &ids()).unwrap();
    let choices = MergeChoices {
        fields: BTreeMap::from([("title".into(), "b/two/m2.vcf".into())]),
        drop: vec![p.items[2].key.clone(), p.items[4].key.clone()],
    };
    let w = plan(&index(), &ids(), &choices).unwrap();
    let Write::Put { card, .. } = &w[0] else {
        panic!()
    };
    let t = card.write();
    assert!(t.contains("TITLE:Lead") && !t.contains("maya@work") && !t.contains("Office"));
    assert_eq!(card.list("CATEGORIES"), ["Family"]);
}

#[test]
fn what_cannot_be_merged() {
    let ix = index();
    let one = vec!["a/one/maya.vcf".to_string(); 2];
    assert_eq!(preview(&ix, &one), Err("bad_request"));
    let gone = vec!["a/one/maya.vcf".into(), "a/one/no.vcf".into()];
    assert_eq!(preview(&ix, &gone), Err("not_found"));
    let group = vec!["a/one/maya.vcf".into(), "b/two/team.vcf".into()];
    assert_eq!(preview(&ix, &group), Err("bad_request"));
    let mut entries = ix.entries.clone();
    entries
        .iter_mut()
        .for_each(|e| e.writable = e.book == "a/one");
    assert_eq!(preview(&Index::new(entries), &ids()), Err("read_only"));
}
