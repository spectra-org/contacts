use spectra_contacts_core::model::{ContactInput, Labeled};

use super::*;

fn card(body: &str) -> Card {
    Card::parse(&format!("BEGIN:VCARD\r\n{body}END:VCARD\r\n")).unwrap()
}

#[test]
fn preferred_address_v3_v4_and_first() {
    let v3 = card(
        "VERSION:3.0\r\nEMAIL;TYPE=HOME:a@h.example\r\nEMAIL;TYPE=INTERNET,PREF:a@w.example\r\n",
    );
    assert_eq!(preferred_email(&v3).as_deref(), Some("a@w.example"));
    let v4 = card(
        "VERSION:4.0\r\nEMAIL;PREF=2:two@x.example\r\nEMAIL;PREF=1:one@x.example\r\nEMAIL:none@x.example\r\n",
    );
    assert_eq!(preferred_email(&v4).as_deref(), Some("one@x.example"));
    let plain = card("VERSION:3.0\r\nEMAIL:first@x.example\r\nEMAIL:second@x.example\r\n");
    assert_eq!(preferred_email(&plain).as_deref(), Some("first@x.example"));
    assert_eq!(preferred_email(&card("VERSION:3.0\r\nEMAIL: \r\n")), None);
    let e = emails(&v3);
    assert_eq!(e[0].kinds, ["home"]);
    assert!(e[1].pref && e[1].kinds == ["internet"]);
}

#[test]
fn names_fall_back() {
    assert_eq!(
        display_name(&card("FN:Ana Souza\r\nN:Souza;Ana;;;\r\n")),
        "Ana Souza"
    );
    assert_eq!(display_name(&card("N:Souza;Ana;;;\r\n")), "Ana Souza");
    assert_eq!(display_name(&card("ORG:Acme;Sales\r\n")), "Acme");
    assert_eq!(display_name(&card("EMAIL:x@y.example\r\n")), "x@y.example");
}

#[test]
fn the_three_group_forms() {
    assert_eq!(kind(&card("FN:Ana\r\n")), Kind::Person);
    let v4 = card(
        "VERSION:4.0\r\nKIND:group\r\nFN:Family\r\nMEMBER:urn:uuid:ana-1\r\nMEMBER:mailto:oma@x.example\r\n",
    );
    assert_eq!(kind(&v4), Kind::Group);
    assert_eq!(members(&v4), ["ana-1", "mailto:oma@x.example"]);
    let apple = card(
        "VERSION:3.0\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nFN:Team\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:b-2\r\n",
    );
    assert_eq!(kind(&apple), Kind::Group);
    assert_eq!(members(&apple), ["b-2"]);
}

#[test]
fn an_edit_keeps_what_it_does_not_know() {
    let mut c = card(
        "VERSION:3.0\r\nUID:u\r\nFN:Old\r\nN:Old;;;;\r\nEMAIL:old@x.example\r\nPHOTO;ENCODING=b:AAAA\r\nCATEGORIES:Family\r\nX-SOCIAL:keep\r\n",
    );
    let input = ContactInput {
        given: "Ana".into(),
        family: "Souza".into(),
        emails: vec![
            Labeled {
                value: "a@w.example".into(),
                kinds: vec!["work".into()],
                pref: true,
                ..Default::default()
            },
            Labeled {
                value: "a@h.example".into(),
                kinds: vec!["home".into()],
                pref: false,
                ..Default::default()
            },
        ],
        phones: vec![Labeled {
            value: "+49 1".into(),
            kinds: vec!["cell".into()],
            pref: false,
            ..Default::default()
        }],
        note: "hi, there".into(),
        ..Default::default()
    };
    apply(&mut c, &input);
    let c = Card::parse(&c.write()).unwrap();
    assert_eq!(display_name(&c), "Ana Souza");
    assert_eq!(c.parts("N"), ["Souza", "Ana", "", "", ""]);
    assert_eq!(preferred_email(&c).as_deref(), Some("a@w.example"));
    assert_eq!(c.all("EMAIL").count(), 2);
    assert_eq!(c.text("NOTE").as_deref(), Some("hi, there"));
    assert!(c.first("PHOTO").is_some() && c.first("X-SOCIAL").is_some());
    assert_eq!(c.list("CATEGORIES"), ["Family"]);
    assert!(c.first("ORG").is_none());
    let v4 = new_card("n-1", &input);
    assert_eq!(v4.version(), "4.0");
    assert_eq!(v4.all("EMAIL").next().unwrap().param("PREF"), ["1"]);
}
