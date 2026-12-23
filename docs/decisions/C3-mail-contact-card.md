# C3 What Mail's contact card asks: `features`, `lookup`, `add_address`, the default book, Open in Contacts
Status: accepted (you, 2026-12-23: "CR1 CC1 CA1", Mail's M19) · Source: you (M19's picks) + inferred (everything below not quoted). Mail's side: [M19](https://github.com/spectra-org/mail/blob/master/docs/decisions/M19-contact-card.md).

**Decision (inferred):**
- **The protocol stays version 1; additions are announced:** the service's `hello` carries `features` (`["lookup", "add_address", "remove_address", "default_book"]`, absent from an older service). A client asks only for what is listed, so an older Contacts is "not offered" to Mail, never an error; a version bump would break the Mail already released (M13 asks version 1 only).
- **`lookup {req, addresses}`** (at most 200, any case; more are ignored) → **`found {req, items: [{address, id, name, company, photo, book, writable}]}`**, the known addresses only (one missing is "not a contact"), each address once, lower case. An address in two contacts: the contact that prefers it (`PREF`/`TYPE=pref`), else the first by name. Answered from the index like `complete`: hidden books (C2) are left out by construction.
- **`add_address {req, id, address}`** → `saved`: the address as one more `EMAIL` after the card's last one (vCard 3: `TYPE=INTERNET`), written with the card's ETag like any edit (`conflict`, `read_only`, `not_found`, `bad_request` for something that is no address). An address the contact has already (any case) is `ok` with nothing written.
- **`remove_address {req, id, address}`** → `saved`: the address off the contact (every `EMAIL` equal to it, any case); none such is `ok`, nothing written. Mail's Undo of Add to existing. Not in M19's list (inferred: Undo needs it, and a whole `save` from Mail would round-trip every field it does not know).
- **The default book:** `save` with neither `id` nor `book` puts the new contact into **`default_book`** (config: a book by name, id, `<account>/<id>` or address, like `hide_books`), else, when that names no writable synced book, the first writable book of the first account (the config's order), else any writable one; none: `bad_request`. Mail's one-press Add (CA1) sends no book.
- **Open in Contacts is a command:** `spectra-contacts app --contact <id>` asks the running window's IPC `show(id)` (target `contactsapp`): All contacts, the search cleared, that contact open, the window raised. None running: the window starts (as `app open`) and is asked again until it answers (8 s). The service never owns the window.

**Flaws:**
- `features` is a second way to say what a peer speaks beside `version`; it is cheap and keeps released Mail working, but every new message must be listed.
- `lookup` answers from the last sync: a contact added on the server shows after the next sync's `changed`.
- `--contact` on a window still starting polls its IPC for up to 8 s; a slow start shows the list without the contact.
- Undo of Add to existing removes the address even when someone else added the same address in between (the card's ETag guards the write, not the meaning).

**Open:**
- Later: `lookup` by phone number (a Phone app), a `get` by address for one request less.
