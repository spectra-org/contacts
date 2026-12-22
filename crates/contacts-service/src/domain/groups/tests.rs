use std::collections::HashMap;

use spectra_contacts_core::model::Completion;

use crate::domain::index::tests::*;

#[test]
fn every_form_becomes_a_group() {
    let ix = fixture();
    let g = ix.groups();
    let names: Vec<_> = g
        .iter()
        .map(|g| (g.name.as_str(), g.source.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("Board games", "categories"),
            ("Club", "apple"),
            ("Family", "categories"),
            ("Sub", "kind"),
            ("Team", "kind"),
        ]
    );
    let fam = &g[2];
    assert_eq!((fam.members.len(), fam.with_email), (5, 4));
    assert_eq!(g[1].members, ["mac/card/x1.vcf"]);
    assert_eq!(g[4].members.len(), 3, "a gone member is left out");
}

#[test]
fn family_expands_to_preferred_addresses_once() {
    let ix = fixture();
    let x = ix.expand("cat:nc/contacts:Family").unwrap();
    let mails: Vec<_> = x.addresses.iter().map(|a| a.email.as_str()).collect();
    assert_eq!(
        mails,
        [
            "ana@work.example",
            "clara@example.org",
            "maya@example.org",
            "TOMAS@example.org"
        ]
    );
    assert_eq!(x.skipped.len(), 1);
    assert_eq!(
        (x.skipped[0].name.as_str(), x.skipped[0].reason.as_str()),
        ("Oma", "no_email")
    );
    assert!(ix.expand("cat:nc/contacts:Nobody").is_none());
}

#[test]
fn nested_group_cards_and_a_cycle() {
    let ix = fixture();
    let x = ix.expand("rad/main/team.vcf").unwrap();
    let mails: Vec<_> = x.addresses.iter().map(|a| a.email.as_str()).collect();
    assert_eq!(
        mails,
        [
            "bea@example.org",
            "bo@example.org",
            "cy@example.org",
            "list@example.org"
        ]
    );
    let y = ix.expand("rad/main/sub.vcf").unwrap();
    assert_eq!(y.addresses.len(), 4, "sub → team → sub stops");
    assert_eq!(
        ix.expand("mac/card/club.vcf").unwrap().addresses[0].email,
        "xia@example.org"
    );
    assert!(
        ix.expand("rad/main/b1.vcf").is_none(),
        "a person is no group"
    );
}

#[test]
fn completion_groups_first_then_used_people() {
    let ix = fixture();
    let mut used = HashMap::new();
    let c = ix.complete("fam", None, &used);
    assert!(
        matches!(&c[0], Completion::Group { name, members: 5, with_email: 4, .. } if name == "Family")
    );
    let c = ix.complete("souza", None, &used);
    let mails: Vec<_> = c
        .iter()
        .filter_map(|c| match c {
            Completion::Contact { email, .. } => Some(email.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(mails[0], "ana@work.example", "preferred first");
    assert!(!mails.contains(&"") && mails.len() == 6);
    used.insert("maya@example.org".to_string(), 3);
    let c = ix.complete("souza", Some(2), &used);
    assert_eq!(c.len(), 2);
    assert!(matches!(&c[0], Completion::Contact { email, .. } if email == "maya@example.org"));
    assert!(ix.complete("  ", None, &used).is_empty());
    assert!(ix.complete("zzz", None, &used).is_empty());
}
