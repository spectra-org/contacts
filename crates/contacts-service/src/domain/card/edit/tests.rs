use spectra_contacts_core::model::{ContactInput, Labeled};

use super::*;
use crate::domain::card::{
    addresses, anniversary, emails, impps, name, nickname, org, phones, related, urls,
};

fn card(body: &str) -> Card {
    Card::parse(&format!("BEGIN:VCARD\r\n{body}END:VCARD\r\n")).unwrap()
}

/// What the editor sends when nothing was touched.
fn untouched(c: &Card) -> ContactInput {
    let n = name(c);
    ContactInput {
        given: n.given,
        family: n.family,
        prefix: Some(n.prefix),
        middle: Some(n.middle),
        suffix: Some(n.suffix),
        nickname: Some(nickname(c)),
        org: org(c).0,
        department: Some(org(c).1),
        title: c.text("TITLE").unwrap_or_default(),
        role: Some(c.text("ROLE").unwrap_or_default()),
        emails: emails(c),
        phones: phones(c),
        addresses: addresses(c),
        urls: Some(urls(c)),
        impps: Some(impps(c)),
        related: Some(related(c)),
        birthday: c.text("BDAY").unwrap_or_default(),
        anniversary: Some(anniversary(c)),
        note: c.text("NOTE").unwrap_or_default(),
        etag: None,
        photo_file: None,
    }
}

const FULL: &str = "VERSION:3.0\r\nUID:u\r\nFN:Dr. Ana B. Souza\r\nN:Souza;Ana;Bea;Dr.;\r\n\
NICKNAME:Nana\r\nORG:Acme;Sales;North\r\nTITLE:Lead\r\nROLE:Buyer\r\n\
item1.EMAIL;TYPE=INTERNET;X-ID=7:a@w.example\r\nitem1.X-ABLabel:_$!<Other>!$_\r\n\
TEL;VALUE=uri;TYPE=\"voice,cell\":tel:+49-1\r\n\
ADR;TYPE=HOME;LABEL=\"1 Main St\":;Flat 2;1 Main St;Town;BY;80331;DE\r\n\
URL:https://example.org/a,b\r\nIMPP;X-SERVICE-TYPE=Jabber:xmpp:a@example.org\r\n\
RELATED;TYPE=spouse;VALUE=text:Ben\r\nRELATED:urn:uuid:other\r\n\
BDAY:1990-03-14\r\nX-ANNIVERSARY:2015-06-01\r\nNOTE:one\\ntwo\r\n\
CATEGORIES:Family\r\nPHOTO;ENCODING=b;TYPE=JPEG:AAAA\r\nX-SOCIAL;X-P=q:keep\r\n";

#[test]
fn saving_nothing_changed_changes_nothing() {
    for body in [
        FULL,
        "VERSION:3.0\r\nFN:Grandma\r\n",
        "VERSION:3.0\r\nFN:Acme Ltd\r\nORG:Acme\r\n",
        "VERSION:4.0\r\nFN:Ana\r\nEMAIL;PREF=2:a@x.example\r\nEMAIL;PREF=1:a@x.example\r\n",
    ] {
        let before = card(body);
        let mut after = before.clone();
        apply(&mut after, &untouched(&before));
        assert_eq!(after, before);
    }
}

#[test]
fn the_fields_as_shown() {
    let c = card(FULL);
    let i = untouched(&c);
    assert_eq!((i.given.as_str(), i.family.as_str()), ("Ana", "Souza"));
    assert_eq!(i.prefix.as_deref(), Some("Dr."));
    assert_eq!(i.department.as_deref(), Some("Sales, North"));
    assert_eq!(i.emails[0].kinds, ["internet", "other"]);
    assert_eq!(i.phones[0].value, "+49-1");
    assert_eq!(i.addresses[0].parts[3], "Town");
    assert_eq!(
        i.addresses[0].value,
        "Flat 2, 1 Main St, Town, BY, 80331, DE"
    );
    assert_eq!(i.related.unwrap().len(), 1, "a link is not a name");
    assert_eq!(i.anniversary.as_deref(), Some("2015-06-01"));
    let only_fn = untouched(&card("FN:Grandma\r\n"));
    assert_eq!(only_fn.given, "Grandma");
}

#[test]
fn a_changed_line_keeps_what_the_app_does_not_show() {
    let mut c = card(FULL);
    let mut i = untouched(&c);
    i.emails[0].value = "new@w.example".into();
    i.phones[0].value = "+49 2".into();
    i.addresses[0].parts[2] = "2 Side St".into();
    apply(&mut c, &i);
    let out = c.write().replace("\r\n ", "");
    assert!(out.contains("item1.EMAIL;TYPE=INTERNET;X-ID=7:new@w.example"));
    assert!(out.contains("item1.X-ABLABEL:_$!<Other>!$_"));
    assert!(out.contains("TEL;VALUE=uri;TYPE=\"voice,cell\":tel:+49 2"));
    assert!(out.contains("ADR;TYPE=HOME:;Flat 2;2 Side St;Town;BY;80331;DE"));
    assert!(out.contains("RELATED:urn:uuid:other"));
    assert!(out.contains("X-SOCIAL;X-P=q:keep"));
}

#[test]
fn labels_removal_and_new_lines() {
    let mut c = card(FULL);
    let mut i = untouched(&c);
    i.emails[0].kinds = vec!["work".into()];
    i.emails[0].pref = true;
    i.emails.push(Labeled {
        value: "b@x.example".into(),
        kinds: vec!["Club".into()],
        ..Default::default()
    });
    i.phones.clear();
    i.urls = Some(vec![]);
    i.anniversary = Some("2016-01-01".into());
    apply(&mut c, &i);
    let out = c.write();
    assert!(!out.contains("X-ABLABEL"), "the old label goes");
    assert_eq!(emails(&c)[0].kinds, ["work"]);
    assert!(emails(&c)[0].pref);
    assert_eq!(emails(&c)[1].value, "b@x.example");
    assert!(out.contains("EMAIL;TYPE=Club:b@x.example"));
    assert!(phones(&c).is_empty() && urls(&c).is_empty());
    assert_eq!(c.text("X-ANNIVERSARY").as_deref(), Some("2016-01-01"));
    assert!(c.first("ANNIVERSARY").is_none());
}

#[test]
fn names_and_company() {
    let mut c = card(FULL);
    let mut i = untouched(&c);
    i.given = "Anna".into();
    i.org = "Initech".into();
    apply(&mut c, &i);
    assert_eq!(c.parts("N"), ["Souza", "Anna", "Bea", "Dr.", ""]);
    assert_eq!(c.text("FN").as_deref(), Some("Dr. Anna Bea Souza"));
    assert_eq!(c.parts("ORG"), ["Initech", "Sales", "North"]);
    i.department = Some("Ops".into());
    i.nickname = Some(String::new());
    apply(&mut c, &i);
    assert_eq!(c.parts("ORG"), ["Initech", "Ops"]);
    assert!(c.first("NICKNAME").is_none());
    let mut company = card("FN:Acme\r\nORG:Acme\r\n");
    let mut i = untouched(&company);
    i.org = "Acme Ltd".into();
    apply(&mut company, &i);
    assert_eq!(company.text("FN").as_deref(), Some("Acme Ltd"));
    assert!(company.first("N").is_none());
}

#[test]
fn an_older_client_leaves_the_new_fields_alone() {
    let mut c = card(FULL);
    let i = ContactInput {
        given: "Ana".into(),
        family: "Souza".into(),
        org: "Acme".into(),
        title: "Lead".into(),
        emails: vec![Labeled {
            value: "a@w.example".into(),
            kinds: vec!["internet".into(), "other".into()],
            ..Default::default()
        }],
        phones: phones(&c),
        addresses: addresses(&c)
            .into_iter()
            .map(|a| Labeled {
                parts: vec![],
                src: None,
                ..a
            })
            .collect(),
        birthday: "1990-03-14".into(),
        note: "one\ntwo".into(),
        ..Default::default()
    };
    let before = c.clone();
    apply(&mut c, &i);
    assert_eq!(c, before);
}

#[test]
fn a_new_card_holds_every_field() {
    let i = ContactInput {
        given: "Ana".into(),
        family: "Souza".into(),
        prefix: Some("Dr.".into()),
        nickname: Some("Nana".into()),
        org: "Acme".into(),
        department: Some("Sales".into()),
        role: Some("Buyer".into()),
        anniversary: Some("2015-06-01".into()),
        addresses: vec![Labeled {
            parts: ["", "", "1 Main St", "Town", "", "80331", "DE"]
                .map(String::from)
                .to_vec(),
            kinds: vec!["home".into()],
            ..Default::default()
        }],
        urls: Some(vec![Labeled {
            value: "https://example.org".into(),
            ..Default::default()
        }]),
        related: Some(vec![Labeled {
            value: "Ben".into(),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let c = Card::parse(&new_card("n", &i).write()).unwrap();
    let got = untouched(&c);
    assert_eq!(c.text("FN").as_deref(), Some("Dr. Ana Souza"));
    assert_eq!(got.addresses[0].parts[5], "80331");
    assert_eq!(got.urls.unwrap()[0].value, "https://example.org");
    assert_eq!(got.related.unwrap()[0].value, "Ben");
    assert_eq!(c.parts("ORG"), ["Acme", "Sales"]);
    assert_eq!(c.text("ANNIVERSARY").as_deref(), Some("2015-06-01"));
}
