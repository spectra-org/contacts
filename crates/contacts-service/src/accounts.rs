//! The contacts's accounts in the app (the accounts kit): accounts
//! added in the app live in `<state>/contacts/accounts.json`, those of the
//! config (`[[contacts.accounts]]`) are managed by it (locked here). The
//! service runs the accounts page's actions (`actor`, `actions`): sign-ins
//! behind the kit's `LoginFlow` (`nextcloud`: Login Flow v2; `password`: a
//! CardDAV password), Test connection behind `ConnectionTest` (`test`), and
//! their part of `state.contacts` (`view`), and the shared Nextcloud
//! account (`shared`: use it, or let a sign-in become it). Passwords only in
//! the keyring, under the account's name (a shared one's at
//! `spectra/<shared name>`), or where the config points.

mod actions;
mod actor;
mod auto;
mod keep;
pub mod nextcloud;
pub mod password;
mod shared;
pub mod test;
pub mod view;

pub use actor::{Ctx, Handle, Msg, spawn};
pub use auto::use_shared_if_none;
pub use view::{AccountsState, compose};

/// An account's keyring key: its name (`spectra-contacts login` stores it
/// so), so existing sign-ins keep working.
pub fn key(name: &str) -> &str {
    name
}
