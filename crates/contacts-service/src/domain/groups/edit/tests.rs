use spectra_contacts_core::model::ContactInput;

use super::*;
use crate::domain::Index;
use crate::domain::index::tests::*;

fn cats(w: &Write) -> (String, Vec<String>) {
    match w {
        Write::Put { id, card, .. } => (id.clone().unwrap(), card.list("CATEGORIES")),
        Write::Delete { .. } => panic!("a put"),
    }
}

#[test]
fn new_groups_take_their_books_form() {
    let ix = fixture();
    assert_eq!(form_for(&ix, NC, false), "categories");
    assert_eq!(form_for(&ix, RAD, true), "kind");
    assert_eq!(form_for(&ix, MAC, false), "apple");
    assert_eq!(form_for(&ix, "new/book", true), "categories");
    assert_eq!(form_for(&ix, "new/book", false), "kind");
    let w = save(
        &ix,
        None,
        Some(RAD),
        "Pals",
        &["rad/main/b1.vcf".into()],
        false,
        "g-1",
    )
    .unwrap();
    let Write::Put { id: None, card, .. } = &w[0] else {
        panic!()
    };
    assert_eq!(card.text("KIND").as_deref(), Some("group"));
    assert_eq!(card.text("MEMBER").as_deref(), Some("urn:uuid:b1"));
    let w = save(
        &ix,
        None,
        Some(MAC),
        "Pals",
        &["mac/card/x1.vcf".into()],
        false,
        "g-2",
    )
    .unwrap();
    let Write::Put { card, .. } = &w[0] else {
        panic!()
    };
    assert_eq!(card.version(), "3.0");
    assert!(card.first("X-ADDRESSBOOKSERVER-MEMBER").is_some());
    let w = save(
        &ix,
        None,
        Some(NC),
        "Pals",
        &["nc/contacts/ben.vcf".into()],
        true,
        "x",
    )
    .unwrap();
    assert_eq!(
        cats(&w[0]),
        (
            "nc/contacts/ben.vcf".into(),
            vec!["Board games".into(), "Pals".into()]
        )
    );
    assert_eq!(
        save(&ix, None, Some(NC), "Pals", &[], true, "x"),
        Err("bad_request")
    );
    assert_eq!(
        save(
            &ix,
            None,
            Some(NC),
            "Pals",
            &["rad/main/b1.vcf".into()],
            true,
            "x"
        ),
        Err("other_book")
    );
}

#[test]
fn categories_rename_and_membership_touch_only_changed_cards() {
    let ix = fixture();
    let keep: Vec<String> = ["ana", "clara", "maya", "oma"]
        .iter()
        .map(|n| format!("nc/contacts/{n}.vcf"))
        .collect();
    let w = save(
        &ix,
        Some("cat:nc/contacts:Family"),
        None,
        "Family",
        &keep,
        true,
        "",
    )
    .unwrap();
    assert_eq!(w.len(), 1);
    assert_eq!(cats(&w[0]), ("nc/contacts/tomas.vcf".into(), vec![]));
    let w = save(
        &ix,
        Some("cat:nc/contacts:Family"),
        None,
        "Familie",
        &keep,
        true,
        "",
    )
    .unwrap();
    assert_eq!(w.len(), 5);
    assert_eq!(cats(&w[0]).1, ["Board games", "Familie"]);
    let w = delete(&ix, "cat:nc/contacts:Board games").unwrap();
    assert_eq!(w.len(), 2);
    assert_eq!(cats(&w[0]).1, ["Family"]);
}

#[test]
fn group_cards_rewrite_members_and_keep_mailto() {
    let ix = fixture();
    let w = save(
        &ix,
        Some("rad/main/sub.vcf"),
        None,
        "Sub 2",
        &["rad/main/b1.vcf".into()],
        false,
        "",
    )
    .unwrap();
    let Write::Put { card, etag, .. } = &w[0] else {
        panic!()
    };
    assert_eq!(etag.as_deref(), Some("\"sub.vcf\""));
    let m: Vec<_> = card.all("MEMBER").map(|p| p.text()).collect();
    assert_eq!(
        m,
        ["urn:uuid:b1", "urn:uuid:team", "mailto:list@example.org"],
        "a nested group stays"
    );
    assert_eq!(card.text("FN").as_deref(), Some("Sub 2"));
    assert!(
        matches!(&delete(&ix, "rad/main/team.vcf").unwrap()[0], Write::Delete { id, .. } if id == "rad/main/team.vcf")
    );
    assert_eq!(delete(&ix, "rad/main/b1.vcf"), Err("not_found"));
}

#[test]
fn contacts_save_and_read_only_books() {
    let mut ix = fixture();
    let input = ContactInput {
        given: "Neu".into(),
        ..Default::default()
    };
    let w = save_contact(&ix, None, Some(RAD), &input, "n-1").unwrap();
    assert!(matches!(w[..], [Write::Put { id: None, .. }]));
    assert_eq!(
        save_contact(&ix, None, Some(RAD), &ContactInput::default(), "n"),
        Err("bad_request")
    );
    let mut e = ix.entries.clone();
    e.iter_mut().for_each(|e| e.writable = false);
    ix = crate::domain::Index::new(e);
    assert_eq!(
        save_contact(&ix, Some("rad/main/b1.vcf"), None, &input, ""),
        Err("read_only")
    );
    assert_eq!(delete_contact(&ix, "rad/main/b1.vcf"), Err("read_only"));
    assert_eq!(delete(&ix, "rad/main/team.vcf"), Err("read_only"));
}

#[test]
fn a_contact_moves_between_books() {
    let ix = fixture();
    let id = "nc/contacts/ben.vcf";
    let input = ContactInput {
        given: "Ben".into(),
        family: "Okafor".into(),
        ..Default::default()
    };
    let w = save_contact(&ix, Some(id), Some(RAD), &input, "").unwrap();
    let [
        Write::Put {
            id: None,
            book,
            card,
            etag: None,
        },
        Write::Delete { id: old, etag },
    ] = &w[..]
    else {
        panic!("{w:?}")
    };
    assert_eq!((book.as_str(), old.as_str()), (RAD, id));
    assert!(etag.is_some(), "the old one deleted over its ETag");
    assert_eq!(card.uid(), "ben");
    assert_eq!(card.list("CATEGORIES"), ["Board games"]);
    let w = save_contact(&ix, Some(id), Some(NC), &input, "").unwrap();
    assert!(matches!(w[..], [Write::Put { id: Some(_), .. }]));
}

#[test]
fn an_edit_of_an_older_version_is_a_conflict() {
    let ix = fixture();
    let id = "rad/main/b1.vcf";
    let mut input = ContactInput {
        given: "Bea".into(),
        etag: Some("\"old\"".into()),
        ..Default::default()
    };
    assert_eq!(
        save_contact(&ix, Some(id), None, &input, ""),
        Err("conflict")
    );
    input.etag = ix.get(id).unwrap().etag.clone();
    assert!(save_contact(&ix, Some(id), None, &input, "").is_ok());
}

#[test]
fn a_member_change_keeps_members_that_are_no_known_person() {
    let ix = fixture();
    let w = save(
        &ix,
        Some("rad/main/team.vcf"),
        None,
        "Team",
        &["rad/main/b3.vcf".into(), "rad/main/sub.vcf".into()],
        false,
        "",
    )
    .unwrap();
    let Write::Put { card, .. } = &w[0] else {
        panic!()
    };
    assert_eq!(
        crate::domain::card::members(card),
        ["b3", "sub", "gone"],
        "the nested group and the unknown one stay"
    );
}

#[test]
fn a_card_without_a_name_can_still_be_saved() {
    let mut e = vec![entry(
        RAD,
        "n.vcf",
        "VERSION:3.0\r\nUID:n\r\nEMAIL:n@x.example\r\n",
    )];
    e.push(entry(
        RAD,
        "g.vcf",
        "VERSION:3.0\r\nUID:g\r\nFN:Grandma\r\n",
    ));
    let ix = Index::new(e);
    let input = ContactInput::default();
    assert!(save_contact(&ix, Some("rad/main/n.vcf"), None, &input, "").is_ok());
    // A name can't be taken away entirely.
    assert_eq!(
        save_contact(&ix, Some("rad/main/g.vcf"), None, &input, ""),
        Err("bad_request")
    );
}
