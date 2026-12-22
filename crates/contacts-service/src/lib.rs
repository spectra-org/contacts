//! The contacts service: CardDAV accounts synced into a local store, the
//! contacts and groups answered from memory over the socket. The domain
//! (vCards, groups) knows no I/O; `ports` name what it needs, `adapters`
//! give it (CardDAV over spectra-dav, SQLite). `run` is the loop on the
//! service's own bus (`hub`), `service` the socket and its clients,
//! `accounts` the accounts page, `cli` the command line.

pub mod accounts;
pub mod adapters;
pub mod cli;
pub mod domain;
pub mod http;
pub mod hub;
pub mod login;
pub mod ports;
pub mod run;
pub mod secret;
pub mod service;
pub mod sync;

pub use spectra_contacts_core::config;

pub use config::Config;
pub use http::{Transport, system_transport};
pub use run::{Clock, Deps, run, system_clock};
pub use secret::{Keyring, SecretStore};
