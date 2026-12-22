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
    assert!(!a.book_on("work", false));
    assert!(a.book_on("contacts", false));
    assert!(!a.book_on("z-app-generated--contactsinteraction--recent", false));
    assert!(a.book_on("z-app-generated--contactsinteraction--recent", true));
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
