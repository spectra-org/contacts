use super::*;
use crate::ports::RemoteCard;

fn book(key: &str, url: &str) -> BookRow {
    let (account, id) = key.split_once('/').unwrap();
    BookRow {
        key: key.into(),
        account: account.into(),
        id: id.into(),
        name: id.into(),
        url: url.into(),
        token: None,
        writable: true,
    }
}

fn rc(url: &str, etag: &str, fn_: &str) -> RemoteCard {
    RemoteCard {
        url: url.into(),
        etag: Some(etag.into()),
        data: format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{fn_}\r\nFN:{fn_}\r\nEND:VCARD\r\n"),
    }
}

#[test]
fn a_sync_lands_and_the_next_one_moves_it() {
    let mut db = Db::memory().unwrap();
    db.set_book(&book("nc/contacts", "https://x/c/")).unwrap();
    db.apply(
        "nc/contacts",
        &Changes {
            token: Some("t1".into()),
            full: true,
            changed: vec![
                rc("https://x/c/a.vcf", "1", "A"),
                rc("https://x/c/b.vcf", "1", "B"),
            ],
            removed: vec![],
        },
    )
    .unwrap();
    assert_eq!(db.books().unwrap()[0].token.as_deref(), Some("t1"));
    assert_eq!(db.known("nc/contacts").unwrap().len(), 2);
    db.apply(
        "nc/contacts",
        &Changes {
            token: Some("t2".into()),
            full: false,
            changed: vec![rc("https://x/c/a.vcf", "2", "A2")],
            removed: vec!["https://x/c/b.vcf".into()],
        },
    )
    .unwrap();
    let e = db.entries().unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].id, "nc/contacts/a.vcf");
    assert_eq!(e[0].card.text("FN").as_deref(), Some("A2"));
    assert_eq!(e[0].etag.as_deref(), Some("2"));
    db.set_book(&BookRow {
        name: "Renamed".into(),
        ..book("nc/contacts", "https://x/c/")
    })
    .unwrap();
    assert_eq!(
        db.counts("nc/contacts").unwrap(),
        1,
        "a rename keeps the cards"
    );
    db.set_book(&book("nc/contacts", "https://y/c/")).unwrap();
    assert_eq!(
        db.counts("nc/contacts").unwrap(),
        0,
        "a moved book starts over"
    );
    assert_eq!(db.books().unwrap()[0].token, None);
}

#[test]
fn books_gone_take_their_cards() {
    let db = Db::memory().unwrap();
    db.set_book(&book("a/x", "https://x/")).unwrap();
    db.set_book(&book("b/y", "https://y/")).unwrap();
    db.put_card(
        "b/y",
        "https://y/1.vcf",
        None,
        "BEGIN:VCARD\r\nFN:Q\r\nEND:VCARD\r\n",
    )
    .unwrap();
    assert_eq!(db.retain_books(&["a/x".into()]).unwrap(), 1);
    assert!(db.entries().unwrap().is_empty());
}

#[test]
fn used_counts_addresses_case_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(&dir.path().join("contacts/contacts.db")).unwrap();
    db.used_add(
        &[
            "Ana@Work.example".into(),
            "ana@work.example".into(),
            "no-at".into(),
        ],
        5,
    )
    .unwrap();
    assert_eq!(db.used().unwrap().get("ana@work.example"), Some(&2));
    assert_eq!(db.used().unwrap().len(), 1);
}
