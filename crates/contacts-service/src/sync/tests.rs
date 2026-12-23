use spectra_contacts_core::config::file::parse_contacts_toml;
use spectra_contacts_core::model::ContactInput;

use super::*;
use crate::adapters::carddav::tests::{CONTACTS, FOREIGN, PHOTO, nextcloud, remote};
use crate::domain::groups::edit;
use spectra_dav::fake::BASE;

fn account(extra: &str) -> Account {
    parse_contacts_toml(&format!(
        "[[accounts]]\nname = \"nc\"\nurl = \"https://dav.example.invalid/remote.php/dav\"\nusername = \"me\"\n{extra}"
    ))
    .unwrap()
    .accounts
    .remove(0)
}

fn cfg(text: &str) -> Config {
    parse_contacts_toml(text).unwrap()
}

#[spectra_rt::test]
async fn an_account_lands_whole_nextclouds_generated_books_off() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    let out = sync_account(&r, &mut db, &cfg(""), &account(""))
        .await
        .unwrap();
    assert_eq!(out.keep, ["nc/contacts"]);
    let hidden: Vec<&str> = out.hidden.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(hidden, ["Recently contacted", "Accounts"]);
    let ix = Index::new(db.entries().unwrap());
    let fam = ix.expand("cat:nc/contacts:Family").unwrap();
    assert_eq!(fam.addresses.len(), 4);
    assert_eq!(fam.skipped[0].name, "Oma");
    assert_eq!(ix.groups().len(), 3, "Family, Team, Club");
    let on = cfg("recently_contacted = true\nsystem_address_book = true\n");
    let out = sync_account(&r, &mut db, &on, &account("")).await.unwrap();
    assert_eq!(out.keep.len(), 3);
    let ix = Index::new(db.entries().unwrap());
    assert_eq!(ix.complete("robin", None, &Default::default()).len(), 1);
    let out = sync_account(
        &r,
        &mut db,
        &cfg(""),
        &account("[accounts.books]\ncontacts = { enable = false }\n"),
    )
    .await
    .unwrap();
    assert!(out.keep.is_empty());
    assert!(db.entries().unwrap().is_empty(), "a book turned off leaves");
}

#[spectra_rt::test]
async fn a_hidden_book_is_never_asked_for_nor_completed() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    let c = cfg("system_address_book = true\nhide_books = [\"Contacts\"]\n");
    let out = sync_account(&r, &mut db, &c, &account("")).await.unwrap();
    assert_eq!(out.keep, ["nc/z-server-generated--system"]);
    assert!(
        !s.requests()
            .iter()
            .any(|(m, u)| m == "REPORT" && u.ends_with(CONTACTS)),
        "the hidden book is not synced"
    );
    let ix = Index::new(db.entries().unwrap());
    assert!(ix.complete("souza", None, &Default::default()).is_empty());
    assert!(ix.group("cat:nc/contacts:Family").is_none());
    assert_eq!(ix.rows(None, "").len(), 1, "Robin only");
}

#[spectra_rt::test]
async fn linked_photos_only_from_the_accounts_own_server() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    let t = tempfile::tempdir().unwrap();
    let photos = Photos::new(t.path().join("photos"));
    let a = account("");
    sync_account(&r, &mut db, &cfg(""), &a).await.unwrap();
    let mut failed = HashSet::new();
    let made = sync_photos(&r, &mut db, &photos, &a, &mut failed)
        .await
        .unwrap();
    assert_eq!(made, 1, "Maya's, not Clara's elsewhere");
    let gets: Vec<String> = s
        .requests()
        .into_iter()
        .filter(|(m, _)| m == "GET")
        .map(|(_, u)| u)
        .collect();
    assert_eq!(gets, [format!("{BASE}{PHOTO}")]);
    assert!(
        s.log
            .lock()
            .unwrap()
            .iter()
            .all(|q| q.url != FOREIGN && (q.method != "GET" || q.auth.is_some()))
    );
    let ix = Index::new(db.entries().unwrap());
    let maya = ix.get("nc/contacts/maya.vcf").unwrap();
    let first = photo::key(&maya.card, maya.etag.as_deref()).unwrap();
    assert!(photos.have(&first).is_some());
    sync_photos(&r, &mut db, &photos, &a, &mut failed)
        .await
        .unwrap();
    assert_eq!(s.count("GET"), 1, "made once");
    // A new version of the card (its photo changed behind the same link):
    // fetched again under a new key.
    let path = format!("{CONTACTS}maya.vcf");
    let (_, vcard) = s.object(&path).unwrap();
    s.put_object(&path, "\"maya-2\"", &vcard);
    sync_account(&r, &mut db, &cfg(""), &a).await.unwrap();
    let made = sync_photos(&r, &mut db, &photos, &a, &mut failed)
        .await
        .unwrap();
    assert_eq!((made, s.count("GET")), (1, 2));
    let ix = Index::new(db.entries().unwrap());
    let maya = ix.get("nc/contacts/maya.vcf").unwrap();
    let second = photo::key(&maya.card, maya.etag.as_deref()).unwrap();
    assert_ne!(second, first);
    assert!(photos.have(&second).is_some());
}

#[spectra_rt::test]
async fn a_photo_over_the_cap_is_initials_not_offline() {
    let s = nextcloud();
    let big = vec![0x89; crate::adapters::photos::MAX_BYTES + 1];
    s.route_bytes("GET", PHOTO, 200, &big);
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    let t = tempfile::tempdir().unwrap();
    let photos = Photos::new(t.path().join("photos"));
    let a = account("");
    sync_account(&r, &mut db, &cfg(""), &a).await.unwrap();
    let mut failed = HashSet::new();
    let made = sync_photos(&r, &mut db, &photos, &a, &mut failed)
        .await
        .unwrap();
    assert_eq!((made, failed.len()), (0, 1));
}

#[spectra_rt::test]
async fn the_second_sync_asks_only_for_changes() {
    let s = nextcloud();
    let r = remote(&s);
    let mut db = Db::memory().unwrap();
    sync_account(&r, &mut db, &cfg(""), &account(""))
        .await
        .unwrap();
    let reports = s.count("REPORT");
    sync_account(&r, &mut db, &cfg(""), &account(""))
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
    sync_account(&r, &mut db, &cfg(""), &account(""))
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
