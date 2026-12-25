# Spectra Contacts: details

For contributors and for setups beyond the README: how it works now, the CLI and the config. The decision is [C1](decisions/C1-contacts-app.md), the looks are in [designs](designs/README.md) (CW1, CA1; CG3 is Mail's).

## How it works now
- **Service (`spectra-contacts serve`):** started by the window, Mail or the CLI when none answers on its socket (`$XDG_RUNTIME_DIR/spectra-contacts.sock`), stops 10 s after its last client. Syncs every account at start, every `refresh_min` (15) and on `sync`: discovery (`.well-known/carddav` too), the address books, then `sync-collection` (RFC 6578) or, where a server has none, the ETag listing and `addressbook-multiget`; only changed cards are fetched. Cards are kept as the server sent them in `<state>/spectra/contacts/contacts.db` (SQLite, 0600) and answered from memory.
- **Groups, three forms, one shape:** Nextcloud's `CATEGORIES`, vCard 4 group cards (`KIND:group`, `MEMBER:urn:uuid:`, `mailto:` members too) and Apple's (`X-ADDRESSBOOKSERVER-KIND:group`). Group cards may nest (a cycle is cut). A change is written back in the group's own form; a new group takes its book's (categories on Nextcloud, else group cards).
- **For Mail (socket, protocol version 1):** `complete` (groups first, then people with an address, ranked by how often Mail sent to them via `used`; accents ignored), `expand` (each member's preferred address: `PREF`/`TYPE=pref`, else the first; once each; members without one named in `skipped`), `groups`, `list`, `get`, writes (`save`, `delete`, `save_group`, `delete_group`, with the cards' ETags: a card changed meanwhile is refused as `conflict` and synced again). For Mail's contact card (C3, announced in the hello's `features`): `lookup` (which of up to 200 addresses are contacts: id, name, company, photo, book, writable), `add_address` and `remove_address` (one `EMAIL` more or less, ETag-guarded), and `save` without a book puts a new contact into `default_book`, else the first writable book of the first account. `state` carries counts and account states only, never a name or an address; `changed` says when to ask again.
- **Accounts:** the kit's accounts page (CA1): Nextcloud (Login Flow v2, on the user's press) or CardDAV (address, user, password; Test connection). With no account of its own, the shared Nextcloud account another app signed in is taken by itself, once (like Calendar); `[[accounts]]` in the config are shown locked, with `password_file` / `password_command`. Nextcloud's "Recently contacted" and system ("Accounts", the server's users) books are off unless `recently_contacted = true` / `system_address_book = true`; `hide_books` leaves out any other (by name, id, `<account>/<id>` or address): a hidden book is not synced, stored, shown or completed for Mail, and the accounts page names it (C2).
- **Window (CW1):** sidebar (New contact, All contacts, the address books per account (none when one book is shown: a one-source look), the groups, Accounts), the list with search and letter headings (photo or initials, the name, one quiet line: the preferred address, else the phone; C2 CL1a), the detail (a contact's facts; a group with Write to group and the members without an address named), the editor (C5: every field the detail shows, with labels and the preferred mark, address parts, a many-line note, the picture (C4), groups, the address book (moving it), Delete contact; only what you change is written, everything else on the card stays byte for byte). A group's page renames and deletes it. Write opens Mail's compose window. While a screen is shared (`sharing = "initials"`, default) only initials show.
- **Photos (C2):** a card's `PHOTO`, inline or linked on the account's own server (never another server), becomes a 160 px thumbnail in `<state>/spectra/contacts/photos`; the list, the detail and Mail's `complete` (`photo`, a path) show it, initials otherwise. A linked one is fetched (as bytes, at most 8 MiB, the kit's `get_bytes`, which refuses another origin) with the sync, and again only when the card's ETag changes (its key holds the ETag).
- **Editing the picture (C4):** the editor's avatar picks a file (the desktop's chooser through `pick_photo`, else Qt's own dialog) or takes a dropped one; Save sends its path (`photo_file`, "" removes). The service makes it a square JPEG (at most 512 px and 90 KB) and writes it as the card's version does; a file that is no picture is `bad_photo` and nothing is written.
- **CLI:** `spectra-contacts list|sync|status|search|groups|expand|complete|login|logout|app|quit|restart` (`spectra-contacts help`). `app --contact <id>` opens the window on one contact (the window's IPC `show(id)`; Mail's Open in Contacts).

```toml
# ~/.config/spectra/contacts.toml (optional; accounts are added in the window)
refresh_min = 15
recently_contacted = false
system_address_book = false   # Nextcloud's "Accounts"
hide_books = []               # e.g. ["Work", "cloud/birthdays"]
default_book = ""             # where a new contact from Mail goes, e.g. "Personal"
sharing = "initials"   # or "shown"
decorations = "auto"   # or "app", "system", "none": no desktop title bar on KDE/GNOME, the window's own buttons (WC1)
```

## Checks

`nix develop -c cargo test --workspace`; `nix develop -c tools/gallery/render.sh <out> all` (the window off-screen with fake data); `nix develop -c tools/live-check <spectra-contacts>` (a local radicale with every group form, `tools/fake-carddav`, inside `tools/sandbox`).
