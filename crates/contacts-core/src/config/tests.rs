use super::file::{parse_contacts_toml, parse_spectra_toml};
use super::*;

#[test]
fn defaults_and_own_file() {
    let c = parse_contacts_toml("").unwrap();
    assert_eq!(c.refresh_min, 15);
    assert_eq!(c.sharing, Sharing::Initials);
    assert!(!c.recently_contacted);
    let c = parse_contacts_toml(
        "enable = true\nrefresh_min = 30\nsharing = \"shown\"\n[[accounts]]\nname = \"cloud\"\nurl = \"https://c.example/remote.php/dav\"\nusername = \"me\"\npassword_file = \"/run/pw\"\n[accounts.books]\nwork = { enable = false }\n",
    )
    .unwrap();
    assert!(c.enable && c.enable_set);
    assert_eq!(c.sharing, Sharing::Shown);
    let a = &c.accounts[0];
    let b = |id| BookRef {
        id,
        name: "",
        url: "",
    };
    assert!(!c.book_shown(a, b("work")));
    assert!(c.book_shown(a, b("contacts")));
    assert!(!c.book_shown(a, b("z-app-generated--contactsinteraction--recent")));
    assert!(!c.book_shown(a, b("z-server-generated--system")));
    let on = Config {
        recently_contacted: true,
        system_address_book: true,
        ..c.clone()
    };
    assert!(on.book_shown(a, b("z-app-generated--contactsinteraction--recent")));
    assert!(on.book_shown(a, b("z-server-generated--system")));
}

#[test]
fn hide_books_by_name_id_key_or_address() {
    let c = parse_contacts_toml(
        "hide_books = [\"birthdays\", \"cloud/work\", \"https://c.example/remote.php/dav/addressbooks/users/me/old\", \"Kollegen\"]\n[[accounts]]\nname = \"cloud\"\nurl = \"https://c.example/remote.php/dav\"\n[accounts.books]\nkeep = { enable = true }\n",
    )
    .unwrap();
    let a = &c.accounts[0];
    let shown = |id: &str, name: &str| {
        let url = format!("https://c.example/remote.php/dav/addressbooks/users/me/{id}/");
        c.book_shown(
            a,
            BookRef {
                id,
                name,
                url: &url,
            },
        )
    };
    assert!(shown("contacts", "Contacts"));
    assert!(!shown("birthdays", "Birthdays"), "by id");
    assert!(!shown("work", "Work"), "by account/id");
    assert!(!shown("old", "Old"), "by address, slash or not");
    assert!(!shown("team", "kollegen"), "by name, any case");
    assert!(shown("keep", "Kollegen"), "the account's own enable wins");
    assert!(
        parse_contacts_toml("system_address_book = true\n")
            .unwrap()
            .system_address_book
    );
}

#[test]
fn spectra_table_and_checks() {
    let c = parse_spectra_toml("[bar]\nx = 1\n[contacts]\nrefresh_min = 60\n").unwrap();
    assert_eq!(c.refresh_min, 60);
    for bad in [
        "refresh_min = 1",
        "[[accounts]]\nname = \"a b\"\nurl = \"https://x\"",
        "[[accounts]]\nname = \"a\"\nurl = \"http://example.org\"",
        "[[accounts]]\nname = \"a\"\nurl = \"https://x\"\n[[accounts]]\nname = \"a\"\nurl = \"https://y\"",
        "nope = 1",
    ] {
        assert!(parse_contacts_toml(bad).is_err(), "{bad}");
    }
    assert!(check_url("http://127.0.0.1:5232/").is_ok());
}

#[test]
fn a_new_contact_goes_to_the_default_book() {
    let c = parse_contacts_toml(
        "[[accounts]]\nname = \"b\"\nurl = \"https://b.example/dav\"\n[[accounts]]\nname = \"a\"\nurl = \"https://a.example/dav\"\n",
    )
    .unwrap();
    let book = |account, id, name, writable| Synced {
        account,
        book: BookRef { id, name, url: "" },
        writable,
    };
    let books = [
        book("a", "contacts", "Contacts", true),
        book("b", "shared", "Shared", false),
        book("b", "work", "Work", true),
    ];
    assert_eq!(
        c.book_for_new(&books).as_deref(),
        Some("b/work"),
        "first account's first writable"
    );
    let named = |d: &str| Config {
        default_book: d.into(),
        ..c.clone()
    };
    assert_eq!(
        named("contacts").book_for_new(&books).as_deref(),
        Some("a/contacts")
    );
    assert_eq!(
        named("CONTACTS").book_for_new(&books).as_deref(),
        Some("a/contacts")
    );
    assert_eq!(
        named("b/shared").book_for_new(&books).as_deref(),
        Some("b/work"),
        "read-only: the fallback"
    );
    assert_eq!(c.book_for_new(&books[1..2]), None);
    let c2 = parse_contacts_toml("default_book = \"Family\"\n").unwrap();
    assert_eq!(c2.default_book, "Family");
}

#[test]
fn the_window_decorations_default_to_auto() {
    assert_eq!(
        parse_contacts_toml("").unwrap().decorations,
        Decorations::Auto
    );
    let c = parse_contacts_toml("decorations = \"system\"\n").unwrap();
    assert_eq!(c.decorations, Decorations::System);
    assert!(parse_contacts_toml("decorations = \"both\"\n").is_err());
}
