//! Delete over the socket: the card goes from the server (with its ETag)
//! and from the list.

use super::*;

#[spectra_rt::test]
async fn a_deleted_contact_leaves_the_server_and_the_list() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = harness(
        &t,
        &format!(
            "[[accounts]]\nname = \"cloud\"\nurl = \"{BASE}/remote.php/dav\"\nusername = \"me\"\n"
        ),
    );
    let path = "/remote.php/dav/addressbooks/users/me/contacts/clara.vcf";
    let id = "cloud/contacts/clara.vcf";
    let check = async {
        let mut c = Client::connect(&sock).await;
        c.state(|i| i.accounts.first().is_some_and(|a| a.status == "ok"))
            .await;
        assert!(dav.object(path).is_some());
        c.send(&ClientMsg::Delete {
            req: "d".into(),
            id: id.into(),
        })
        .await;
        let error = c
            .until(|m| match m {
                ServerMsg::Saved { req, error, .. } if req == "d" => Some(error),
                _ => None,
            })
            .await;
        assert_eq!(error, None);
        assert!(dav.object(path).is_none());
        c.send(&ClientMsg::List {
            req: "l".into(),
            book: None,
            group: None,
            query: String::new(),
        })
        .await;
        let rows = c
            .until(|m| match m {
                ServerMsg::Contacts { req, contacts } if req == "l" => Some(contacts),
                _ => None,
            })
            .await;
        assert!(!rows.is_empty() && rows.iter().all(|r| r.id != id));
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}
