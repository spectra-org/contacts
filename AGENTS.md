# this repo: notes for agents
The brief for this repo; the project-wide rules follow at the end. Tier: experimental.

## Rules
- Its own optional app, built like [calendar](https://github.com/spectra-org/calendar) and [mail](https://github.com/spectra-org/mail) (C1): `crates/contacts-core` (config, the socket protocol, paths, launch; what Mail depends on), `crates/contacts-service` (`spectra-contacts`: the service, `domain/`, `ports/`, `adapters/`, the store, the CLI), `shell/` (the window), `nix/`. Decisions in `docs/decisions` (C1…), mockups in `docs/designs`.
- Kit only: Rust `spectra-dav` (WebDAV and CardDAV transport, shell 186), `spectra-rt`, `spectra-servicekit`, `spectra-accounts`, `spectra-secret`, `spectra-qsapp`; QML by links only. Other apps reach it only over its socket (versioned hello) or `spectra-contacts-core`.
- **Domain driven:** the domain (address books, contacts, groups) knows no server; CardDAV and Nextcloud are adapters behind ports. vCard and group rules live here, never in the kit (the kit keeps only DAV transport).
- **Never contact the user's Nextcloud or any real CardDAV server, never their keyring:** tests use the kit's fake DAV server (`spectra-dav`, feature `fake`) and `FakeStore`; live checks a local radicale in `kit/tools/sandbox` with `password_file`.
- **The shared Nextcloud account (shell 174):** used through `spectra-accounts` only (the shared file and the `spectra/<name>` keyring entry); never another app's own secret; never only possible that way (plain CardDAV and Contacts' own sign-in stay whole paths).
- **Privacy:** names, addresses, numbers and photos never reach the daemon; logs carry counts and ids only; while sharing the window shows initials only.
- **No browser by itself:** Login Flow v2's page opens only on the user's press.
- Mockups before visuals; every board lands in `docs/designs/mockups` with `canvas.json` and a README row.
- **Layout:** `domain/` (vcard, card, groups and their writes, the index, completion; no I/O), `ports.rs` (`Remote`), `adapters/carddav.rs` and `adapters/sqlite.rs`, `sync.rs` (an account, a book, a change's writes), `run/` (the loop), `service/` (socket), `accounts/` (as Calendar's), `cli/`.
- **Live test:** `nix develop -c tools/live-check <spectra-contacts>` (radicale with every group form in `tools/sandbox`); the gallery `tools/gallery/render.sh <out> all`, look at the PNGs; `GALLERY_ENTRY=signin-probe.qml tools/gallery/render.sh <out>` fails when a sign-in or a state push rebuilds rows (the flicker guard); `nix build .#checks.x86_64-linux.vm-kde-signin` signs in on Plasma (KWin, KWallet) and fails on a window unmapped, mapped again or a page made again (needs KVM); `nix develop -c tools/sandbox tools/budget-probe/run.sh <spectra-contacts>` times the window to its first rows (500 more cards, photos; each step printed).

## Project-wide rules
How the project works (decisions, looks, tooling, releases, the safety rules): https://github.com/spectra-org/shell/blob/master/AGENTS.md and the kit's AGENTS.md (the safety rules, repeated in every repo once code lands here).
