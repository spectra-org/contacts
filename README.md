# Spectra Contacts

CardDAV address books on the desktop: your contacts and groups from Nextcloud or any CardDAV server, a small window to view and edit them, and a service other apps ask: [Mail](https://github.com/spectra-org/mail) completes addresses and sends to a group from it. It works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

**Status:** planned. Only the decision and the mockups exist: [docs/decisions](docs/decisions/README.md), [docs/designs](docs/designs/README.md). The code follows once the looks are picked.

## How it works now
Nothing is built yet. The plan (decision [C1](docs/decisions/C1-contacts-app.md)): a service `spectra-contacts` syncs address books over the kit's `spectra-dav` into a local SQLite store and answers Mail on its socket (complete, groups, expand); the window shows the list, a contact, a group, and edits in place; Nextcloud groups (categories), vCard 4 and Apple group cards all show as groups.

## License
GPL-3.0-only, like every Spectra repo.
