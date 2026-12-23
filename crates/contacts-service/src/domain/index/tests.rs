use super::*;

pub fn entry(book: &str, file: &str, body: &str) -> Entry {
    let card = Card::parse(&format!("BEGIN:VCARD\r\n{body}END:VCARD\r\n")).unwrap();
    Entry {
        id: format!("{book}/{file}"),
        book: book.into(),
        href: format!("/dav/{book}/{file}"),
        etag: Some(format!("\"{file}\"")),
        card,
        writable: true,
        photo: None,
    }
}

pub const NC: &str = "nc/contacts";
pub const RAD: &str = "rad/main";
pub const MAC: &str = "mac/card";

/// The mockups' Family (Nextcloud categories) and two group-card books.
pub fn fixture() -> Index {
    let p = |file: &str, uid: &str, fn_: &str, rest: &str| {
        entry(
            NC,
            file,
            &format!("VERSION:3.0\r\nUID:{uid}\r\nFN:{fn_}\r\n{rest}"),
        )
    };
    Index::new(vec![
        p(
            "ana.vcf",
            "ana",
            "Ana Souza",
            "EMAIL;TYPE=HOME:ana@home.example\r\nEMAIL;TYPE=WORK,pref:ana@work.example\r\nCATEGORIES:Family,Board games\r\n",
        ),
        p(
            "clara.vcf",
            "clara",
            "Clara Souza",
            "EMAIL:clara@example.org\r\nCATEGORIES:Family\r\n",
        ),
        p(
            "maya.vcf",
            "maya",
            "Maya Souza",
            "EMAIL:maya@example.org\r\nCATEGORIES:Family\r\n",
        ),
        p(
            "oma.vcf",
            "oma",
            "Oma",
            "TEL;TYPE=HOME:+49 30 1\r\nCATEGORIES:Family\r\n",
        ),
        p(
            "tomas.vcf",
            "tomas",
            "Tomás Souza",
            "EMAIL:TOMAS@example.org\r\nEMAIL:ana@WORK.example\r\nCATEGORIES:Family\r\n",
        ),
        p(
            "ben.vcf",
            "ben",
            "Ben Okafor",
            "EMAIL:ben@example.org\r\nORG:Acme\r\nCATEGORIES:Board games\r\n",
        ),
        entry(
            RAD,
            "b1.vcf",
            "VERSION:4.0\r\nUID:b1\r\nFN:Bea\r\nEMAIL:bea@example.org\r\n",
        ),
        entry(
            RAD,
            "b2.vcf",
            "VERSION:4.0\r\nUID:b2\r\nFN:Bo\r\nEMAIL:bo@example.org\r\n",
        ),
        entry(
            RAD,
            "b3.vcf",
            "VERSION:4.0\r\nUID:b3\r\nFN:Cy\r\nEMAIL:cy@example.org\r\n",
        ),
        entry(
            RAD,
            "team.vcf",
            "VERSION:4.0\r\nUID:team\r\nKIND:group\r\nFN:Team\r\nMEMBER:urn:uuid:b1\r\nMEMBER:urn:uuid:b2\r\nMEMBER:urn:uuid:sub\r\nMEMBER:urn:uuid:gone\r\n",
        ),
        entry(
            RAD,
            "sub.vcf",
            "VERSION:4.0\r\nUID:sub\r\nKIND:group\r\nFN:Sub\r\nMEMBER:urn:uuid:b3\r\nMEMBER:urn:uuid:team\r\nMEMBER:mailto:list@example.org\r\n",
        ),
        entry(
            MAC,
            "x1.vcf",
            "VERSION:3.0\r\nUID:x1\r\nFN:Xia\r\nEMAIL:xia@example.org\r\n",
        ),
        entry(
            MAC,
            "club.vcf",
            "VERSION:3.0\r\nUID:club\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nFN:Club\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:x1\r\n",
        ),
    ])
}

#[test]
fn rows_are_people_by_name_and_search_ignores_accents() {
    let ix = fixture();
    let all = ix.rows(None, "");
    assert_eq!(all.len(), 10, "no group cards");
    assert_eq!(all[0].name, "Ana Souza");
    assert_eq!(all[0].email, "ana@work.example");
    let oma = all.iter().find(|r| r.name == "Oma").unwrap();
    assert_eq!((oma.email.as_str(), oma.phone.as_str()), ("", "+49 30 1"));
    let t = ix.rows(None, "tomas");
    assert_eq!(t.len(), 1);
    assert_eq!(ix.rows(Some(RAD), "").len(), 3);
    assert_eq!(ix.rows(None, "souza ana").len(), 1);
    assert_eq!(ix.rows(None, "acme")[0].name, "Ben Okafor");
}

#[test]
fn a_contact_whole_with_its_groups() {
    let ix = fixture();
    let c = ix.contact("nc/contacts/ana.vcf").unwrap();
    assert_eq!(c.emails.len(), 2);
    assert_eq!(
        c.groups,
        ["cat:nc/contacts:Board games", "cat:nc/contacts:Family"]
    );
    let b = ix.contact("rad/main/b1.vcf").unwrap();
    assert_eq!(b.groups, ["rad/main/team.vcf"]);
    assert!(ix.contact("nope").is_none());
}
