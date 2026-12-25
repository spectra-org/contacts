# The Nix options of the Rust config types (crates/contacts-core/src/config.rs).
# Written to match them until spectra-org/shell/tools/nix-options/gen covers
# this app (the shell takes no Contacts piece yet); keep both in step.
{ lib, o }:
let
  t = lib.types;
  d.Account = t.submodule { options = {
    books = o.opt { type = (t.attrsOf d.BookOverride); description = "Address books by id (the last part of its address, see `spectra-contacts list`)."; };
    kind = o.opt { type = d.Kind; description = "The account type: CardDAV (Nextcloud is CardDAV with its own sign-in)."; rust = "carddav"; };
    name = o.req { type = t.str; description = "Its name: letters, digits, `.`, `_`, `-`."; };
    password_command = o.opt { type = t.str; description = "A command printing the password."; rust = null; };
    password_file = o.opt { type = t.str; description = "A file holding the password (its first line)."; rust = null; };
    url = o.req { type = t.str; description = "The CardDAV address (Nextcloud: `https://cloud.example.org/remote.php/dav`)."; };
    username = o.opt { type = t.str; description = "The CardDAV user."; rust = null; };
  }; };
  d.BookOverride = t.submodule { options = {
    enable = o.opt { type = t.bool; description = "Sync and show it."; rust = true; };
  }; };
  d.Kind = t.enum [ "carddav" ];
  d.Decorations = t.enum [ "auto" "app" "system" "none" ];
  d.Sharing = t.enum [ "initials" "shown" ];
in
{
  accounts = o.opt { type = (t.listOf d.Account); description = "Accounts the config declares (optional): shown \"managed by config\"."; rust = [ ]; };
  duplicates = o.opt { type = t.bool; description = "Suggest cards that look like one person (the window's Duplicates\npage); merging is always your press."; rust = true; };
  enable = o.opt { type = t.bool; description = "Use the contacts app (on where it is installed unless set)."; rust = false; };
  decorations = o.opt { type = d.Decorations; description = "The window's title bar and buttons (`auto`: its own buttons on a\nfloating desktop, none on a tiling one)."; rust = "auto"; };
  default_book = o.opt { type = t.str; description = "Where a new contact goes when the one adding it names no book (Mail's\nAdd to contacts): a book by name, id, `<account>/<id>` or address,\nlike `hide_books`; empty or none writable: the first writable book\nof the first account."; rust = ""; };
  hide_books = o.opt { type = (t.listOf t.str); description = "Address books left out (not synced, not shown, not completed for\nMail), any account: by name (\"Work\"), id (the last part of its\naddress), `<account>/<id>` or address. An account's `books.<id>`\n`enable = true` brings one back."; rust = [ ]; };
  recently_contacted = o.opt { type = t.bool; description = "Nextcloud's \"Recently contacted\" address book (people you mailed,\nkept by Nextcloud): synced and shown when true."; rust = false; };
  refresh_min = o.opt { type = (t.ints.between 5 240); description = "Minutes between syncs (5-240)."; rust = 15; };
  sharing = o.opt { type = d.Sharing; description = "What the window shows while a screen is shared."; rust = "initials"; };
  system_address_book = o.opt { type = t.bool; description = "Nextcloud's system address book of the server's users (\"Accounts\",\n\"Konten\"): synced and shown when true."; rust = false; };
}
