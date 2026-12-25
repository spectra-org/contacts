# Spectra Contacts

CardDAV address books on the Linux desktop. Experimental.

## Features

- Contacts and groups from Nextcloud or any CardDAV server, kept in sync.
- A window to view and edit them, with photos you can set or remove.
- Duplicates: cards that look like one person are suggested; you merge them (with Undo), nothing is lost.
- Understands all three group formats: Nextcloud categories, vCard 4 groups and Apple's.
- [Spectra Mail](https://github.com/spectra-org/mail) completes addresses and writes to whole groups from it.
- Shows only initials while you share your screen.

Works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

## Install

```nix
# flake.nix
inputs.spectra-contacts.url = "github:spectra-org/contacts";

# home-manager
imports = [ inputs.spectra-contacts.homeManagerModules.default ];
programs.spectra.contacts.enable = true;

# or NixOS, without home-manager
imports = [ inputs.spectra-contacts.nixosModules.default ];
programs.spectra.contacts.enable = true;
```

[Spectra Mail](https://github.com/spectra-org/mail) brings Contacts along: with Mail's module you need none of this.

## Usage

```sh
spectra-contacts app             # add an account on first start
spectra-contacts search ana
spectra-contacts sync
```

If another Spectra app already signed in to Nextcloud, Contacts uses that account.

## Configuration

Settings go in `programs.spectra.contacts.settings` or `~/.config/spectra/contacts.toml`. The options, the CLI and how it works: [`docs/details.md`](docs/details.md).

## Development

```sh
nix develop -c cargo test --workspace
nix develop -c tools/gallery/render.sh <outdir> all   # the window off-screen
nix flake check
```

## License

GPL-3.0-only. Shared code comes from the [kit](https://github.com/spectra-org/kit).
