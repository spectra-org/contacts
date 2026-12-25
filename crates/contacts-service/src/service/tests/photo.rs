//! A contact's picture over the socket: picked, written into the card in the
//! card's version, replaced, removed; a file that is no image is refused.

use spectra_contacts_core::model::{Contact, ContactInput};

use super::*;

const ANA: &str = "cloud/contacts/ana.vcf";
const ANA_PATH: &str = "/remote.php/dav/addressbooks/users/me/contacts/ana.vcf";

async fn get(c: &mut Client, id: &str) -> Contact {
    c.send(&ClientMsg::Get {
        req: "g".into(),
        id: id.into(),
    })
    .await;
    c.until(|m| match m {
        ServerMsg::Contact { req, contact } if req == "g" => contact,
        _ => None,
    })
    .await
    .as_ref()
    .clone()
}

/// Saves `id` as it is, with `photo_file`; the saved id or the error.
async fn save(c: &mut Client, id: Option<&str>, photo_file: &str) -> Result<String, String> {
    let now = match id {
        // The fixture cards have no N: the editor's name fields are typed.
        Some(id) => Contact {
            given: "Ana".into(),
            family: "Souza".into(),
            ..get(c, id).await
        },
        None => Contact {
            given: "Nova".into(),
            ..Default::default()
        },
    };
    c.send(&ClientMsg::Save {
        req: "s".into(),
        id: id.map(Into::into),
        book: None,
        contact: ContactInput {
            given: now.given,
            family: now.family,
            emails: now.emails,
            photo_file: Some(photo_file.into()),
            ..Default::default()
        },
    })
    .await;
    c.until(|m| match m {
        ServerMsg::Saved { req, id, error, .. } if req == "s" => {
            Some(error.map_or_else(|| Ok(id.unwrap_or_default()), Err))
        }
        _ => None,
    })
    .await
}

/// The unfolded PHOTO lines of a card on the server.
fn photos(dav: &spectra_dav::fake::Server, path: &str) -> Vec<String> {
    let card = dav.object(path).unwrap().1.replace("\r\n ", "");
    card.lines()
        .filter(|l| l.starts_with("PHOTO"))
        .map(str::to_string)
        .collect()
}

#[spectra_rt::test]
async fn a_picture_is_set_replaced_and_removed() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = harness(
        &t,
        &format!(
            "[[accounts]]\nname = \"cloud\"\nurl = \"{BASE}/remote.php/dav\"\nusername = \"me\"\n"
        ),
    );
    let big = t.path().join("big picture #1.png");
    std::fs::write(&big, crate::adapters::photos::tests::png(900, 700)).unwrap();
    let text = t.path().join("notes.png");
    std::fs::write(&text, "not an image").unwrap();
    let check = async {
        let mut c = Client::connect(&sock).await;
        c.state(|i| i.accounts.first().is_some_and(|a| a.status == "ok"))
            .await;

        c.send(&ClientMsg::PickPhoto { req: "p".into() }).await;
        let picked = c
            .until(|m| match m {
                ServerMsg::Picked {
                    req,
                    path,
                    fallback,
                } if req == "p" => Some((path, fallback)),
                _ => None,
            })
            .await;
        assert_eq!(picked, ("/picked/me.jpg".to_string(), false));

        let before = get(&mut c, ANA).await;
        assert!(before.has_photo && !before.photo.is_empty());
        // Replaced, in the card's version (3.0).
        save(&mut c, Some(ANA), big.to_str().unwrap())
            .await
            .unwrap();
        let p = photos(&dav, ANA_PATH);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].starts_with("PHOTO;ENCODING=b;TYPE=JPEG:/9j/"), "{p:?}");
        let after = get(&mut c, ANA).await;
        assert!(after.photo != before.photo && std::path::Path::new(&after.photo).is_file());
        assert_eq!(after.emails, before.emails);

        for bad in [text.to_str().unwrap(), "/no/such/file", "/dev/zero"] {
            let e = save(&mut c, Some(ANA), bad).await.unwrap_err();
            assert_eq!(e, "bad_photo", "{bad}");
        }
        assert_eq!(photos(&dav, ANA_PATH), p, "nothing written");

        save(&mut c, Some(ANA), "").await.unwrap();
        assert!(photos(&dav, ANA_PATH).is_empty());
        let gone = get(&mut c, ANA).await;
        assert!(!gone.has_photo && gone.photo.is_empty());

        // A new contact is vCard 4: the data URI.
        let id = save(&mut c, None, big.to_str().unwrap()).await.unwrap();
        let file = id.rsplit('/').next().unwrap();
        let p = photos(&dav, &ANA_PATH.replace("ana.vcf", file));
        assert!(
            p[0].starts_with("PHOTO:data:image/jpeg;base64,/9j/"),
            "{p:?}"
        );
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}
