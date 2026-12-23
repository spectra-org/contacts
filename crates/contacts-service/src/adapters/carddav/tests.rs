//! The adapter against the kit's fake DAV server, set up like a Nextcloud
//! with two address books (one read-only, Nextcloud's "Recently contacted").

use std::sync::Arc;

use spectra_dav::fake::{BASE, PASSWORD, Server, home_set, principal};
use spectra_dav::{Auth, Dav, Service};

use super::*;

pub const ROOT: &str = "/remote.php/dav";
pub const HOME: &str = "/remote.php/dav/addressbooks/users/me/";
pub const CONTACTS: &str = "/remote.php/dav/addressbooks/users/me/contacts/";
pub const SYSTEM: &str = "/remote.php/dav/addressbooks/users/me/z-server-generated--system/";
/// A linked photo on the same server (a plain-text image: the kit's fake
/// carries text bodies), and one elsewhere.
pub const PHOTO: &str = "/remote.php/dav/photos/maya.ppm";
pub const PPM: &str = "P3\n2 2\n255\n255 0 0 0 255 0 0 0 255 255 255 255\n";
pub const FOREIGN: &str = "https://photos.example.invalid/clara.jpg";
pub const RECENT: &str =
    "/remote.php/dav/addressbooks/users/me/z-app-generated--contactsinteraction--recent/";

fn book_xml(href: &str, name: &str, write: bool) -> String {
    let privs = if write {
        "<d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege>"
    } else {
        "<d:privilege><d:read/></d:privilege>"
    };
    format!(
        r#"<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><card:addressbook/></d:resourcetype><d:displayname>{name}</d:displayname><d:current-user-privilege-set>{privs}</d:current-user-privilege-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#
    )
}

/// A fake Nextcloud: discovery, two books, the mockups' Family as
/// categories, and a card each in the other two group forms.
pub fn nextcloud() -> Arc<Server> {
    let s = Arc::new(Server::default());
    s.route(
        "PROPFIND",
        ROOT,
        207,
        &principal(ROOT, "/remote.php/dav/principals/users/me/"),
    );
    s.route(
        "PROPFIND",
        "/remote.php/dav/principals/users/me/",
        207,
        &home_set(
            Service::CardDav,
            "/remote.php/dav/principals/users/me/",
            HOME,
        ),
    );
    s.route(
        "PROPFIND",
        HOME,
        207,
        &format!(
            r#"<d:multistatus xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:response><d:href>{HOME}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>{}{}</d:multistatus>"#,
            book_xml(CONTACTS, "Contacts", true),
            book_xml(RECENT, "Recently contacted", false)
        ) .replace("</d:multistatus>", &format!("{}</d:multistatus>", book_xml(SYSTEM, "Accounts", false))),
    );
    s.read_only.lock().unwrap().push(RECENT.into());
    for (file, body) in cards() {
        s.put_object(
            &format!("{CONTACTS}{file}"),
            &format!("\"{file}-1\""),
            &body,
        );
    }
    s.read_only.lock().unwrap().push(SYSTEM.into());
    s.put_object(
        &format!("{SYSTEM}admin.vcf"),
        "\"admin\"",
        &card("admin", "Robin Admin", "EMAIL:robin.admin@example.org\r\n"),
    );
    s.route("GET", PHOTO, 200, PPM);
    s.put_object(
        &format!("{RECENT}r1.vcf"),
        "\"r1\"",
        &card("r1", "Rita", "EMAIL:rita@example.org\r\n"),
    );
    s
}

/// Ana's inline photo: a small PNG, base64.
pub fn png_b64() -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(crate::adapters::photos::tests::png(48, 32))
}

pub fn card(uid: &str, fn_: &str, rest: &str) -> String {
    format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{fn_}\r\n{rest}END:VCARD\r\n")
}

pub fn cards() -> Vec<(&'static str, String)> {
    vec![
        ("ana.vcf", card("ana", "Ana Souza", &format!("EMAIL;TYPE=HOME:ana@home.example\r\nEMAIL;TYPE=WORK,pref:ana@work.example\r\nCATEGORIES:Family\r\nPHOTO;ENCODING=b;TYPE=PNG:{}\r\n", png_b64()))),
        ("clara.vcf", card("clara", "Clara Souza", &format!("EMAIL:clara@example.org\r\nCATEGORIES:Family\r\nPHOTO;VALUE=uri:{FOREIGN}\r\n"))),
        ("maya.vcf", card("maya", "Maya Souza", &format!("EMAIL:maya@example.org\r\nCATEGORIES:Family\r\nPHOTO;VALUE=uri:{BASE}{PHOTO}\r\n"))),
        ("oma.vcf", card("oma", "Oma", "TEL:+49 30 1\r\nCATEGORIES:Family\r\n")),
        ("tomas.vcf", card("tomas", "Tomás Souza", "EMAIL:tomas@example.org\r\nCATEGORIES:Family\r\n")),
        ("team.vcf", "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:team\r\nKIND:group\r\nFN:Team\r\nMEMBER:urn:uuid:ana\r\nMEMBER:urn:uuid:clara\r\nEND:VCARD\r\n".into()),
        ("club.vcf", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:club\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nFN:Club\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:maya\r\nEND:VCARD\r\n".into()),
    ]
}

pub fn remote(s: &Arc<Server>) -> CardDav {
    CardDav {
        dav: Dav::new(
            s.transport(),
            Some(Auth {
                user: "me".into(),
                password: PASSWORD.into(),
            }),
        ),
        url: format!("{BASE}{ROOT}"),
    }
}

#[spectra_rt::test]
async fn lists_address_books_with_their_rights() {
    let s = nextcloud();
    let b = remote(&s).books().await.unwrap();
    assert_eq!(b.len(), 3);
    assert_eq!(b[2].name.as_deref(), Some("Accounts"));
    assert_eq!((b[0].id.as_str(), b[0].writable), ("contacts", true));
    assert_eq!(b[0].name.as_deref(), Some("Contacts"));
    assert!(!b[1].writable);
    assert_eq!(b[0].url, format!("{BASE}{CONTACTS}"));
}

#[spectra_rt::test]
async fn first_sync_then_only_the_changes() {
    let s = nextcloud();
    let r = remote(&s);
    let url = format!("{BASE}{CONTACTS}");
    let c = r.changes(&url, None, &[]).await.unwrap();
    assert!(c.full && c.token.is_some());
    assert_eq!(c.changed.len(), 7);
    let known: Vec<_> = c
        .changed
        .iter()
        .map(|x| (x.url.clone(), x.etag.clone()))
        .collect();
    s.put_object(
        &format!("{CONTACTS}clara.vcf"),
        "\"clara-2\"",
        &card("clara", "Clara S", ""),
    );
    s.objects
        .lock()
        .unwrap()
        .remove(&format!("{CONTACTS}oma.vcf"));
    s.changes
        .lock()
        .unwrap()
        .push((format!("{CONTACTS}oma.vcf"), true));
    let d = r.changes(&url, c.token.as_deref(), &known).await.unwrap();
    assert!(!d.full);
    assert_eq!(d.changed.len(), 1);
    assert!(d.changed[0].data.contains("Clara S"));
    assert_eq!(d.removed, [format!("{BASE}{CONTACTS}oma.vcf")]);
}

#[spectra_rt::test]
async fn without_sync_collection_lists_etags_and_fetches_the_moved() {
    let s = nextcloud();
    let mut r = remote(&s);
    r.dav = Dav::new(
        no_sync(&s),
        Some(Auth {
            user: "me".into(),
            password: PASSWORD.into(),
        }),
    );
    let url = format!("{BASE}{CONTACTS}");
    let mut known: Vec<_> = cards()
        .iter()
        .map(|(f, _)| (format!("{BASE}{CONTACTS}{f}"), Some(format!("\"{f}-1\""))))
        .collect();
    known[0].1 = Some("\"old\"".into());
    known.push((format!("{BASE}{CONTACTS}gone.vcf"), Some("\"g\"".into())));
    let c = r.changes(&url, None, &known).await.unwrap();
    assert!(c.full && c.token.is_none());
    assert_eq!(c.changed.len(), 1, "only ana moved");
    assert_eq!(c.removed, [format!("{BASE}{CONTACTS}gone.vcf")]);
}

#[spectra_rt::test]
async fn writes_carry_their_preconditions() {
    let s = nextcloud();
    let r = remote(&s);
    let url = format!("{BASE}{CONTACTS}new.vcf");
    let e = r.put(&url, &card("n", "New", ""), None).await.unwrap();
    assert!(e.is_some());
    assert!(matches!(
        r.put(&url, &card("n", "New", ""), None).await,
        Err(DavError::Conflict)
    ));
    assert!(
        r.put(&url, &card("n", "Newer", ""), e.as_deref())
            .await
            .is_ok()
    );
    let ro = format!("{BASE}{RECENT}r1.vcf");
    assert!(matches!(
        r.put(&ro, "x", Some("\"r1\"")).await,
        Err(DavError::Forbidden)
    ));
    r.delete(&url, None).await.unwrap();
    assert!(s.object(&format!("{CONTACTS}new.vcf")).is_none());
}

/// A server without sync-collection (501), multiget still there.
fn no_sync(s: &Arc<Server>) -> spectra_dav::Transport {
    let inner = s.transport();
    Arc::new(move |req: spectra_dav::Request| {
        let inner = inner.clone();
        Box::pin(async move {
            if req
                .body
                .as_deref()
                .is_some_and(|b| b.contains("sync-collection"))
            {
                return Ok(spectra_dav::Response {
                    status: 501,
                    ..Default::default()
                });
            }
            inner(req).await
        })
    })
}
