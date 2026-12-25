//! Merging over the socket (C6): suggested, previewed, undone, written
//! after the window, both cards kept when a write is refused, and "not the
//! same" remembered.

use spectra_contacts_core::model::{Duplicate, MergeChoices, MergePreview};

use super::*;

const A: &str = "cloud/contacts/clara.vcf";
const B: &str = "cloud/contacts/clara2.vcf";
const A_PATH: &str = "/remote.php/dav/addressbooks/users/me/contacts/clara.vcf";
const B_PATH: &str = "/remote.php/dav/addressbooks/users/me/contacts/clara2.vcf";
/// The same person as `clara.vcf`: its address, one more number.
const TWIN: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:clara2\r\nFN:Clara S.\r\n\
    EMAIL:CLARA@example.org\r\nTEL:+49 30 555\r\nEND:VCARD\r\n";

async fn suggestions(c: &mut Client) -> Vec<Duplicate> {
    c.send(&ClientMsg::Duplicates { req: "d".into() }).await;
    c.until(|m| match m {
        ServerMsg::Duplicates { req, items } if req == "d" => Some(items),
        _ => None,
    })
    .await
}

async fn preview(c: &mut Client) -> MergePreview {
    c.send(&ClientMsg::MergePreview {
        req: "p".into(),
        ids: vec![A.into(), B.into()],
    })
    .await;
    c.until(|m| match m {
        ServerMsg::MergePreview { req, preview, .. } if req == "p" => preview,
        _ => None,
    })
    .await
    .as_ref()
    .clone()
}

async fn merge(c: &mut Client, req: &str, p: &MergePreview) {
    c.send(&ClientMsg::Merge {
        req: req.into(),
        ids: p.cards.iter().map(|c| c.id.clone()).collect(),
        etags: p.cards.iter().map(|c| c.etag.clone()).collect(),
        choices: MergeChoices::default(),
    })
    .await;
}

async fn saved(c: &mut Client, want: &str) -> Option<String> {
    c.until(|m| match m {
        ServerMsg::Saved { req, error, .. } if req == want => Some(error),
        _ => None,
    })
    .await
}

fn start(t: &tempfile::TempDir) -> (std::path::PathBuf, Opts, Arc<spectra_dav::fake::Server>) {
    let (sock, o, dav) = harness(
        t,
        &format!(
            "[[accounts]]\nname = \"cloud\"\nurl = \"{BASE}/remote.php/dav\"\nusername = \"me\"\n"
        ),
    );
    dav.put_object(B_PATH, "\"t1\"", TWIN);
    (sock, o, dav)
}

async fn ready(sock: &std::path::Path) -> Client {
    let mut c = Client::connect(sock).await;
    c.state(|i| i.accounts.first().is_some_and(|a| a.status == "ok") && i.duplicates == 1)
        .await;
    c
}

#[spectra_rt::test]
async fn undo_writes_nothing_and_a_merge_keeps_the_originals() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = start(&t);
    let state = o.dir.clone();
    let check = async {
        let mut c = ready(&sock).await;
        assert_eq!(suggestions(&mut c).await[0].ids, [B, A]);
        let p = preview(&mut c).await;
        let before = dav.object(A_PATH).unwrap();

        merge(&mut c, "m1", &p).await;
        c.send(&ClientMsg::UndoMerge {
            req: "u".into(),
            merge: "m1".into(),
        })
        .await;
        assert_eq!(saved(&mut c, "u").await, None);
        spectra_rt::time::sleep(Duration::from_millis(700)).await;
        assert_eq!(dav.object(A_PATH).unwrap(), before);
        assert!(dav.object(B_PATH).is_some());

        merge(&mut c, "m2", &p).await;
        assert_eq!(saved(&mut c, "m2").await, None);
        assert!(dav.object(B_PATH).is_none());
        let kept = dav.object(A_PATH).unwrap().1;
        assert!(kept.contains("+49 30 555"), "{kept}");
        assert!(suggestions(&mut c).await.is_empty());
        let originals: Vec<_> = std::fs::read_dir(state.join("merged"))
            .unwrap()
            .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
            .collect();
        assert_eq!(originals.len(), 1);
        assert_eq!(originals[0].matches("BEGIN:VCARD").count(), 2);

        c.send(&ClientMsg::UndoMerge {
            req: "late".into(),
            merge: "m2".into(),
        })
        .await;
        assert_eq!(saved(&mut c, "late").await.as_deref(), Some("too_late"));
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}

#[spectra_rt::test]
async fn a_refused_delete_keeps_both_cards_and_not_the_same_is_remembered() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = start(&t);
    let check = async {
        let mut c = ready(&sock).await;
        let p = preview(&mut c).await;
        merge(&mut c, "m", &p).await;
        // Changed by someone else while the merge waits.
        dav.put_object(B_PATH, "\"t2\"", TWIN);
        assert_eq!(saved(&mut c, "m").await.as_deref(), Some("conflict"));
        assert!(dav.object(A_PATH).is_some() && dav.object(B_PATH).is_some());

        // A preview from before the sync is refused at once.
        merge(&mut c, "old", &p).await;
        assert_eq!(saved(&mut c, "old").await.as_deref(), Some("conflict"));

        assert_eq!(suggestions(&mut c).await.len(), 1);
        c.send(&ClientMsg::NotSame {
            req: "n".into(),
            ids: vec![A.into(), B.into()],
        })
        .await;
        assert_eq!(saved(&mut c, "n").await, None);
        assert!(suggestions(&mut c).await.is_empty());
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}
