use spectra_contacts_core::config::file::parse_contacts_toml;
use spectra_contacts_core::model::ContactInput;

use super::*;
use crate::adapters::carddav::tests::{CONTACTS, nextcloud, remote};
use crate::domain::groups::edit;

fn account(extra: &str) -> Account {
    parse_contacts_toml(&format!(
        "[[accounts]]\nname = \"nc\"\nurl = \"https://dav.example.invalid/remote.php/dav\"\nusername = \"me\"\n{extra}"
    ))
    .unwrap()
    .accounts
    .remove(0)
}

#[spectra_rt::test]
async fn an_account_lands_whole_recently_contacted_off() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    let keep = sync_account(&r, &mut db, &account(""), false)
        .await
        .unwrap();
    assert_eq!(keep, ["nc/contacts"]);
    let ix = Index::new(db.entries().unwrap());
    let fam = ix.expand("cat:nc/contacts:Family").unwrap();
    assert_eq!(fam.addresses.len(), 4);
    assert_eq!(fam.skipped[0].name, "Oma");
    assert_eq!(ix.groups().len(), 3, "Family, Team, Club");
    let keep = sync_account(&r, &mut db, &account(""), true).await.unwrap();
    assert_eq!(keep.len(), 2);
    let keep = sync_account(
        &r,
        &mut db,
        &account("[accounts.books]\ncontacts = { enable = false }\n"),
        false,
    )
    .await
    .unwrap();
    assert!(keep.is_empty());
    assert!(db.entries().unwrap().is_empty(), "a book turned off leaves");
}

#[spectra_rt::test]
async fn the_second_sync_asks_only_for_changes() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    sync_account(&r, &mut db, &account(""), false)
        .await
        .unwrap();
    let reports = s.count("REPORT");
    sync_account(&r, &mut db, &account(""), false)
        .await
        .unwrap();
    assert_eq!(
        s.count("REPORT"),
        reports + 1,
        "one sync-collection, no multiget"
    );
    assert_eq!(db.entries().unwrap().len(), 7);
}

#[spectra_rt::test]
async fn writes_go_out_with_their_etag_and_stay() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    sync_account(&r, &mut db, &account(""), false)
        .await
        .unwrap();
    let ix = Index::new(db.entries().unwrap());
    let w = edit::save(
        &ix,
        Some("cat:nc/contacts:Family"),
        None,
        "Family",
        &["nc/contacts/ana.vcf".into()],
        true,
        "",
    )
    .unwrap();
    assert_eq!(w.len(), 4);
    send(&r, &mut db, &ix, w).await.unwrap();
    let ix = Index::new(db.entries().unwrap());
    assert_eq!(ix.group("cat:nc/contacts:Family").unwrap().members.len(), 1);
    assert!(
        s.object(&format!("{CONTACTS}clara.vcf"))
            .unwrap()
            .1
            .contains("UID:clara")
    );
    assert!(
        !s.object(&format!("{CONTACTS}clara.vcf"))
            .unwrap()
            .1
            .contains("CATEGORIES")
    );
    let input = ContactInput {
        given: "Neu".into(),
        emails: vec![spectra_contacts_core::model::Labeled {
            value: "neu@example.org".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let w = edit::save_contact(&ix, None, Some("nc/contacts"), &input, "neu-1").unwrap();
    let id = send(&r, &mut db, &ix, vec![w]).await.unwrap().unwrap();
    assert_eq!(id, "nc/contacts/neu-1.vcf");
    assert!(s.object(&format!("{CONTACTS}neu-1.vcf")).is_some());
    // Someone else changed Ana meanwhile: the write is refused.
    s.put_object(
        &format!("{CONTACTS}ana.vcf"),
        "\"other\"",
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:ana\r\nFN:Ana\r\nEND:VCARD\r\n",
    );
    let ix = Index::new(db.entries().unwrap());
    let w = edit::delete_contact(&ix, "nc/contacts/ana.vcf").unwrap();
    assert!(matches!(
        send(&r, &mut db, &ix, vec![w]).await,
        Err(SyncError::Dav(DavError::Conflict))
    ));
}
