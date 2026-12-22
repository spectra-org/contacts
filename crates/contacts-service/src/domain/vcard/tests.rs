use super::*;

const NC: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Sabre//Sabre VObject 4.5.4//EN\r\nUID:ana-1\r\nFN:Ana Souza\r\nN:Souza;Ana;;;\r\nEMAIL;TYPE=HOME:ana@home.example\r\nEMAIL;TYPE=WORK,pref:ana@work.example\r\nCATEGORIES:Family,Board games\r\nNOTE:line one\\nline two\\, with comma\r\nX-CUSTOM;X-P=\"a,b\":kept as is\r\nPHOTO;ENCODING=b;TYPE=image/jpeg:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\r\n AAAAAAAAAAAAAAAA\r\nEND:VCARD\r\n";

#[test]
fn unfolds_and_reads_properties() {
    let c = Card::parse(NC).unwrap();
    assert_eq!(c.version(), "3.0");
    assert_eq!(c.text("FN").as_deref(), Some("Ana Souza"));
    assert_eq!(
        c.text("NOTE").as_deref(),
        Some("line one\nline two, with comma")
    );
    assert_eq!(c.list("CATEGORIES"), ["Family", "Board games"]);
    assert_eq!(c.parts("N"), ["Souza", "Ana", "", "", ""]);
    let photo = c.first("PHOTO").unwrap();
    assert!(photo.value.ends_with("AAAAAAAAAAAAAAAA") && !photo.value.contains(' '));
    let x = c.first("X-CUSTOM").unwrap();
    assert_eq!(x.param("X-P"), ["a", "b"]);
}

#[test]
fn writes_what_it_read_unknown_parts_too() {
    let c = Card::parse(NC).unwrap();
    let again = Card::parse(&c.write()).unwrap();
    assert_eq!(again, c);
    assert!(c.write().contains("X-CUSTOM;X-P=\"a,b\":kept as is\r\n"));
    for l in c.write().split("\r\n") {
        assert!(l.len() <= 75, "folded: {l}");
    }
}

#[test]
fn folding_keeps_utf8_whole() {
    let mut c = Card::parse(NC).unwrap();
    c.set_text("NOTE", &"ä".repeat(80));
    let w = c.write();
    assert!(w.split("\r\n").all(|l| l.len() <= 75));
    assert_eq!(
        Card::parse(&w).unwrap().text("NOTE").unwrap(),
        "ä".repeat(80)
    );
}

#[test]
fn groups_params_and_lf_only_input() {
    let c = Card::parse(
        "BEGIN:VCARD\nVERSION:4.0\nitem1.EMAIL;PREF=1;TYPE=\"work,voice\":a@x.example\nitem1.X-ABLABEL:Work\nEND:VCARD\n",
    )
    .unwrap();
    let e = c.first("EMAIL").unwrap();
    assert_eq!(e.group.as_deref(), Some("item1"));
    assert_eq!(e.param("TYPE"), ["work", "voice"]);
    assert_eq!(e.param("PREF"), ["1"]);
}

#[test]
fn not_a_card() {
    assert!(Card::parse("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n").is_none());
    assert!(Card::parse("").is_none());
}

#[test]
fn setters_escape_and_replace() {
    let mut c = Card::new("u-1", "4.0");
    c.set_text("FN", "A; B, C");
    c.set_list("CATEGORIES", &["x,y".into(), "z".into()]);
    c.set_parts("N", &["Doe".into(), "Jo;e".into()]);
    let w = c.write();
    assert!(w.contains("FN:A\\; B\\, C\r\n"), "{w}");
    assert!(w.contains("CATEGORIES:x\\,y,z\r\n"), "{w}");
    assert!(w.contains("N:Doe;Jo\\;e\r\n"), "{w}");
    let c = Card::parse(&w).unwrap();
    assert_eq!(c.uid(), "u-1");
    assert_eq!(c.list("CATEGORIES"), ["x,y", "z"]);
    let mut c = c;
    c.remove("CATEGORIES");
    assert!(c.first("CATEGORIES").is_none());
}
