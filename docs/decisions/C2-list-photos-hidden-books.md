# C2 The list row, contacts' photos, hiding address books
Status: proposed (built as recommended on branch `list`; the picks are yours) · Source: you (2026-12-23: "contacts is missing the option for me to not show certain contact bundles, like nextclouds 'accounts' thing id like to not see, also then i could finally find out how contacts looks with only one source"; "i dont like how the list looks with the ugly yellow no email dot number under everyone"; "the contacts dont have their picture unfortunately") + inferred (everything below not quoted)

**Decision (inferred):**
- **The row (mockup ContactsList): CL1a** (recommended, built): photo or initials, the name, and one quiet second line: the preferred email, else the first phone number, else nothing. No colour and no "no email" text: a missing address matters only when writing to a group, where the group's detail and Mail's completion already name those members. CL1b (a quiet icon where there is no address) and CL1c (one line, a "Without email" filter chip) are the alternatives.
- **Hiding address books: CS1a** (recommended, built), declarative: `hide_books = ["Work", "cloud/old", "https://…/addressbooks/users/me/x/"]` matches a book of any account by name (any case), id, `<account>/<id>` or address; an account's own `[accounts.books] <id> = { enable = … }` still wins. A hidden book is **not synced, not stored, not shown, not completed or expanded for Mail** (the socket answers from the store only, so `complete`, `expand`, `groups` and `list` leave it out by construction). The accounts page names the hidden books ("hidden: Recently contacted, Accounts"); `state.contacts` lists them with `enabled: false`, never their cards.
- **Nextcloud's system address book** (`z-server-generated--system`, "Accounts"/"Konten": the server's users) is **hidden by default**, like "Recently contacted": `system_address_book = true` brings it back. Most people never look up their own Nextcloud's user list as contacts, and on a shared server it fills the list and Mail's completion with strangers.
- **No runtime switch (CS1b not built):** the project's rule is config over clicks, and the config can name a book stably. Could come later, off by default.
- **One visible book:** the sidebar shows All contacts and the groups only (no account heads, no book rows) and the detail drops its "Address book" line, as Mail looks with one account.
- **Photos:** a card's `PHOTO` is read inline (vCard 4 `data:…;base64,`, vCard 3 `ENCODING=b`) or as a link (`VALUE=uri`, an `http(s)` address). A link is fetched only when it is on **the account's own server** (same origin), with the account's sign-in, at most 100 per sync; a link elsewhere is never fetched (it would tell that server who looks) and nothing is sent there. Each photo becomes a 160 px square JPEG thumbnail in `<state>/contacts/photos/<key>.jpg` (0700 folder), key a hash of the PHOTO value, made once, removed when no card has it; one that is no image is not tried again until restart. Decoders: JPEG, PNG, GIF, WebP (the `image` crate, size limits). The list (32 px), the detail (72 px) and Mail's completion (`photo`, a path, in `complete`'s contact items: optional, empty when none, so the protocol stays version 1) show it; initials are the fallback and **while sharing** only initials show.

**Flaws:**
- **Linked photos depend on the kit:** `spectra-dav`'s transport reads every body as text, so a JPEG or PNG on the server fails to arrive (initials shown) until the kit's `Response` carries bytes (one kit change and release). Inline photos, which Nextcloud and most servers use, work now. The fetch path is tested with a plain-text image on the fake server.
- A name match in `hide_books` hides every book of that name in every account; use `<account>/<id>` to be precise.
- Thumbnails are files on disk (private folder), not in the SQLite store: QML's `Image` needs a file.
- Showing the system book again means a full sync of it; hiding it drops its cards at the next sync.

**Open (yours):**
- CL1a, CL1b or CL1c; CS1a or CS1b (or CS1a now and CS1b later, off by default).
- Should the system address book stay hidden by default?
- The kit change for binary bodies (needed for linked photos): now, or when a server you use needs it?
- Later: photos from foreign links behind a config key (off by default), editing a photo.
