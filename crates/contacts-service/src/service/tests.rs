//! The service over its socket, against the fake Nextcloud: the state, the
//! lookups Mail uses, a group change and its push, the privacy, quit.

use std::sync::Arc;
use std::time::Duration;

use spectra_contacts_core::config::Source;
use spectra_contacts_core::model::{Completion, ContactsInfo};
use spectra_contacts_core::protocol::{ClientMsg, ServerMsg, line};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines, NextLine};
use spectra_rt::net::UnixStream;

use super::{Opts, serve};
use crate::adapters::carddav::tests::nextcloud;
use crate::secret::FakeStore;
use spectra_dav::fake::BASE;

mod delete;
mod merge;
mod photo;

const T0: u64 = 1_795_176_000;

struct Client {
    lines: Lines<BufReader<UnixStream>>,
    w: UnixStream,
}

impl Client {
    async fn connect(sock: &std::path::Path) -> Client {
        for _ in 0..100 {
            if let Ok(s) = UnixStream::connect(sock).await {
                return Client {
                    lines: BufReader::new(s.clone()).lines(),
                    w: s,
                };
            }
            spectra_rt::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("no service on {}", sock.display());
    }

    async fn send(&mut self, m: &ClientMsg) {
        self.w.write_all(line(m).as_bytes()).await.unwrap();
    }

    /// The next message that `want` takes (10 s at most).
    async fn until<T>(&mut self, mut want: impl FnMut(ServerMsg) -> Option<T>) -> T {
        let wait = async {
            loop {
                let l = self.lines.next_line().await.unwrap().expect("closed");
                if let Some(t) = want(serde_json::from_str(&l).unwrap()) {
                    return t;
                }
            }
        };
        spectra_rt::time::timeout(Duration::from_secs(10), wait)
            .await
            .expect("no such message")
    }

    async fn state(&mut self, want: impl Fn(&ContactsInfo) -> bool) -> ContactsInfo {
        self.until(|m| match m {
            ServerMsg::State { contacts } if want(&contacts) => Some(*contacts),
            _ => None,
        })
        .await
    }
}

/// The file chooser: always the same picture.
struct Picks;

impl crate::ports::Chooser for Picks {
    fn pick(&self) -> spectra_rt::BoxFuture<'_, Result<crate::ports::Chosen, String>> {
        Box::pin(async { Ok(crate::ports::Chosen::File("/picked/me.jpg".into())) })
    }
}

pub fn harness(
    t: &tempfile::TempDir,
    conf_body: &str,
) -> (std::path::PathBuf, Opts, Arc<spectra_dav::fake::Server>) {
    let sock = t.path().join("s-contacts");
    let conf = t.path().join("contacts.toml");
    std::fs::write(&conf, conf_body).unwrap();
    let store = FakeStore::default();
    store
        .items
        .lock()
        .unwrap()
        .insert("cloud".into(), "fake-pw".into());
    let secrets: Arc<dyn crate::SecretStore> = Arc::new(store);
    let dav = nextcloud();
    let d = dav.clone();
    let src = Source::App(conf);
    let o = Opts {
        socket: sock.clone(),
        deps: Box::new(move || crate::Deps {
            transport: d.transport(),
            secrets: secrets.clone(),
            clock: Arc::new(|| T0),
        }),
        source: Box::new(move || src.clone()),
        dir: t.path().join("state"),
        shutdown: Box::pin(std::future::pending()),
        chooser: Arc::new(Picks),
        undo: Duration::from_millis(400),
    };
    (sock, o, dav)
}

#[spectra_rt::test]
async fn mail_s_lookups_a_group_change_and_quit() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = harness(
        &t,
        &format!(
            "[[accounts]]\nname = \"cloud\"\nurl = \"{BASE}/remote.php/dav\"\nusername = \"me\"\n"
        ),
    );
    let (served, ()) = spectra_rt::future::zip(serve(o), client(&sock, &dav)).await;
    served.unwrap();
    assert!(!sock.exists(), "socket removed");
}

async fn client(sock: &std::path::Path, dav: &spectra_dav::fake::Server) {
    let mut c = Client::connect(sock).await;
    c.until(|m| matches!(m, ServerMsg::Hello { version: 1, .. }).then_some(()))
        .await;
    c.send(&ClientMsg::Hello {
        client: "mail".into(),
    })
    .await;
    let info = c
        .state(|i| i.accounts.first().is_some_and(|a| a.status == "ok"))
        .await;
    assert_eq!((info.contacts, info.groups), (5, 3));
    let books = &info.accounts[0].books;
    let shown: Vec<(&str, bool)> = books.iter().map(|b| (b.name.as_str(), b.enabled)).collect();
    assert_eq!(
        shown,
        [
            ("Contacts", true),
            ("Recently contacted", false),
            ("Accounts", false)
        ],
        "Nextcloud's generated books listed, off"
    );
    let s = serde_json::to_string(&info).unwrap();
    assert!(
        !s.contains("Ana") && !s.contains("example.org"),
        "no names in the state: {s}"
    );

    c.send(&ClientMsg::Complete {
        req: "0".into(),
        query: "robin".into(),
        limit: None,
    })
    .await;
    let none = c
        .until(|m| match m {
            ServerMsg::Completions { req, items } if req == "0" => Some(items),
            _ => None,
        })
        .await;
    assert!(none.is_empty(), "a hidden book is not completed: {none:?}");
    c.send(&ClientMsg::List {
        req: "p".into(),
        book: None,
        group: None,
        query: String::new(),
    })
    .await;
    let rows = c
        .until(|m| match m {
            ServerMsg::Contacts { req, contacts } if req == "p" => Some(contacts),
            _ => None,
        })
        .await;
    let with: Vec<&str> = rows
        .iter()
        .filter(|r| std::path::Path::new(&r.photo).is_file())
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(
        with,
        ["Ana Souza", "Maya Souza"],
        "inline and same-server photos"
    );

    c.send(&ClientMsg::Complete {
        req: "1".into(),
        query: "fam".into(),
        limit: None,
    })
    .await;
    let items = c
        .until(|m| match m {
            ServerMsg::Completions { req, items } if req == "1" => Some(items),
            _ => None,
        })
        .await;
    let Some(Completion::Group {
        id,
        members: 5,
        with_email: 4,
        ..
    }) = items.first().cloned()
    else {
        panic!("{items:?}")
    };
    c.send(&ClientMsg::Expand {
        req: "2".into(),
        group: id.clone(),
    })
    .await;
    let x = c
        .until(|m| match m {
            ServerMsg::Expanded { req, expanded } if req == "2" => expanded,
            _ => None,
        })
        .await;
    assert_eq!(
        x.addresses[0].email, "ana@work.example",
        "the preferred one"
    );
    assert_eq!(x.skipped[0].name, "Oma");

    c.send(&ClientMsg::Used {
        addresses: vec!["maya@example.org".into(), "maya@example.org".into()],
    })
    .await;
    c.until(|m| matches!(m, ServerMsg::Changed).then_some(()))
        .await;
    c.send(&ClientMsg::Complete {
        req: "3".into(),
        query: "souza".into(),
        limit: Some(1),
    })
    .await;
    let items = c
        .until(|m| match m {
            ServerMsg::Completions { req, items } if req == "3" => Some(items),
            _ => None,
        })
        .await;
    assert!(matches!(&items[0], Completion::Contact { email, .. } if email == "maya@example.org"));

    c.send(&ClientMsg::SaveGroup {
        req: "4".into(),
        id: Some(id.clone()),
        book: None,
        name: "Family".into(),
        members: vec![
            "cloud/contacts/ana.vcf".into(),
            "cloud/contacts/oma.vcf".into(),
        ],
    })
    .await;
    let saved = c
        .until(|m| match m {
            ServerMsg::Saved { req, ok, error, .. } if req == "4" => Some((ok, error)),
            _ => None,
        })
        .await;
    assert_eq!(saved, (true, None), "the index has it by the answer");
    let clara = dav
        .object("/remote.php/dav/addressbooks/users/me/contacts/clara.vcf")
        .unwrap()
        .1;
    assert!(!clara.contains("Family"), "{clara}");
    c.send(&ClientMsg::Groups { req: "5".into() }).await;
    let gs = c
        .until(|m| match m {
            ServerMsg::Groups { req, groups } if req == "5" => Some(groups),
            _ => None,
        })
        .await;
    assert_eq!(
        gs.iter()
            .find(|g| g.name == "Family")
            .unwrap()
            .members
            .len(),
        2
    );

    c.send(&ClientMsg::Host { sharing: true }).await;
    let i = c.state(|i| i.sharing).await;
    assert_eq!(i.private, "initials");
    c.send(&ClientMsg::Delete {
        req: "6".into(),
        id: "nope/x/y.vcf".into(),
    })
    .await;
    let e = c
        .until(|m| match m {
            ServerMsg::Saved { req, error, .. } if req == "6" => error,
            _ => None,
        })
        .await;
    assert_eq!(e, "not_found");
    c.send(&ClientMsg::Quit).await;
    c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
}

/// No account of its own, a Nextcloud signed in by another app: Contacts
/// takes it (the shared file and `spectra/nextcloud`), as Calendar does.
#[spectra_rt::test]
async fn takes_the_shared_nextcloud_account() {
    let t = tempfile::tempdir().unwrap();
    let (sock, mut o, dav) = harness(&t, "");
    let state = t.path().join("state").join("spectra").join("contacts");
    std::fs::create_dir_all(&state).unwrap();
    o.dir = state.clone();
    spectra_accounts::shared::edit(&spectra_contacts_core::accounts::shared_file(&state), |f| {
        f.put(spectra_accounts::Shared::new(
            "nextcloud",
            "nextcloud",
            BASE,
            "me",
        ))
    })
    .unwrap()
    .unwrap();
    let store = FakeStore::default();
    store
        .items
        .lock()
        .unwrap()
        .insert("spectra/nextcloud".into(), "fake-pw".into());
    let secrets: Arc<dyn crate::SecretStore> = Arc::new(store);
    o.deps = Box::new(move || crate::Deps {
        transport: dav.transport(),
        secrets: secrets.clone(),
        clock: Arc::new(|| T0),
    });
    let check = async {
        let mut c = Client::connect(&sock).await;
        let i = c
            .state(|i| i.accounts.first().is_some_and(|a| a.status == "ok"))
            .await;
        assert_eq!(i.accounts[0].name, "me");
        assert_eq!(i.accounts[0].auth, "shared");
        assert_eq!(i.contacts, 5);
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}

/// C3 over the socket: the hello's features, `lookup`, a new contact in the
/// default book, an address added and removed again (Mail's card and Undo).
#[spectra_rt::test]
async fn mail_s_contact_card() {
    let t = tempfile::tempdir().unwrap();
    let (sock, o, dav) = harness(
        &t,
        &format!(
            "[[accounts]]\nname = \"cloud\"\nurl = \"{BASE}/remote.php/dav\"\nusername = \"me\"\n"
        ),
    );
    let check = async {
        let mut c = Client::connect(&sock).await;
        let f = c
            .until(|m| match m {
                ServerMsg::Hello { features, .. } => Some(features),
                _ => None,
            })
            .await;
        assert!(f.iter().any(|f| f == "lookup") && f.iter().any(|f| f == "add_address"));
        c.state(|i| i.accounts.first().is_some_and(|a| a.status == "ok"))
            .await;
        c.send(&ClientMsg::Lookup {
            req: "l".into(),
            addresses: vec!["MAYA@example.org".into(), "new@example.org".into()],
        })
        .await;
        let found = c
            .until(|m| match m {
                ServerMsg::Found { req, items } if req == "l" => Some(items),
                _ => None,
            })
            .await;
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].address.as_str(), found[0].name.as_str()),
            ("maya@example.org", "Maya Souza")
        );
        assert!(std::path::Path::new(&found[0].photo).is_file());

        c.send(&ClientMsg::Save {
            req: "n".into(),
            id: None,
            book: None,
            contact: spectra_contacts_core::model::ContactInput {
                given: "Elena".into(),
                family: "Rossi".into(),
                emails: vec![spectra_contacts_core::model::Labeled {
                    value: "elena@verein.example".into(),
                    ..Default::default()
                }],
                ..Default::default()
            },
        })
        .await;
        let (ok, id, error) = c
            .until(|m| match m {
                ServerMsg::Saved { req, ok, id, error } if req == "n" => Some((ok, id, error)),
                _ => None,
            })
            .await;
        assert!(ok, "{error:?}");
        let id = id.unwrap();
        assert!(id.starts_with("cloud/contacts/"), "the default book: {id}");

        c.send(&ClientMsg::AddAddress {
            req: "a".into(),
            id: "cloud/contacts/ana.vcf".into(),
            address: "ana@verein.example".into(),
        })
        .await;
        let ok = c
            .until(|m| match m {
                ServerMsg::Saved { req, ok, .. } if req == "a" => Some(ok),
                _ => None,
            })
            .await;
        assert!(ok);
        let ana = dav
            .object("/remote.php/dav/addressbooks/users/me/contacts/ana.vcf")
            .unwrap()
            .1;
        assert!(ana.contains("ana@verein.example"), "{ana}");
        c.send(&ClientMsg::Lookup {
            req: "l2".into(),
            addresses: vec!["ana@verein.example".into(), "elena@verein.example".into()],
        })
        .await;
        let found = c
            .until(|m| match m {
                ServerMsg::Found { req, items } if req == "l2" => Some(items),
                _ => None,
            })
            .await;
        assert_eq!(found.len(), 2, "both known now: {found:?}");

        c.send(&ClientMsg::RemoveAddress {
            req: "r".into(),
            id: "cloud/contacts/ana.vcf".into(),
            address: "ana@verein.example".into(),
        })
        .await;
        c.until(|m| match m {
            ServerMsg::Saved { req, ok: true, .. } if req == "r" => Some(()),
            _ => None,
        })
        .await;
        let ana = dav
            .object("/remote.php/dav/addressbooks/users/me/contacts/ana.vcf")
            .unwrap()
            .1;
        assert!(!ana.contains("ana@verein.example"), "{ana}");
        c.send(&ClientMsg::Quit).await;
        c.until(|m| matches!(m, ServerMsg::Bye).then_some(())).await;
    };
    let (served, ()) = spectra_rt::future::zip(serve(o), check).await;
    served.unwrap();
}
