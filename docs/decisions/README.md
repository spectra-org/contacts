# Contacts' decisions

Decisions that concern Contacts only, numbered C1, C2, …; the project's shared history and the template are in [the shell's `docs/decisions`](https://github.com/spectra-org/shell/tree/master/docs/decisions) (186: the shared DAV code this app syncs with). Status and source words as there (`proposed`, `accepted`, …; `you` = the owner's words, `inferred` = the agent's reading). Mockups: `../designs/`.

| # | Decision | Status |
| --- | --- | --- |
| C1 | [The app: CardDAV address books and groups (Nextcloud's CATEGORIES, vCard 4 and Apple group cards), SQLite, the kit's accounts with the shared Nextcloud account, a socket for Mail's completion and group expansion](C1-contacts-app.md) | accepted: CW1, CG3, CA1; groups to Bcc by default (Mail's `[compose] group_bcc`), preferred addresses, the shared Nextcloud account taken by itself |
| C2 | [The list row (CL1a: a quiet second line, no "no email" mark), photos from the cards (inline and on the account's own server, thumbnails), hiding address books by the config (`hide_books`; Nextcloud's system "Accounts" book off by default), the one-source look](C2-list-photos-hidden-books.md) | proposed: built as recommended (CL1a, CS1a), picks open |
| C3 | [What Mail's contact card asks: `features` in the hello, `lookup`, `add_address` and `remove_address`, the `default_book` for a new contact, `app --contact <id>`](C3-mail-contact-card.md) | accepted (M19: CR1, CC1, CA1) |
| C4 | [The picture is editable: pick or drop a file, cut to a square of 512 px at most, under 90 KB, written in the card's vCard version](C4-contact-photo.md) | accepted (look PE1 inferred) |
| C5 | [Everything shown can be edited (all name, work and contact fields, labels, groups, moving and deleting); a save writes only what changed](C5-edit-every-field.md) | accepted (look EF1 inferred) |
| C6 | [Duplicates: detected by email, number and name; merged only on your press; a 6 s undo; originals kept 30 days](C6-merge-duplicates.md) | accepted: DU1, MG1 |

## Questions for you
C2: CL1a, CL1b or CL1c; CS1a or CS1b; the system address book hidden by default? C1's **Open** lists the later ones.
