//! The contacts' wire types: `state` (accounts, sync, privacy; never a
//! contact) and the data clients ask for (contacts, groups, completions,
//! expansions).

mod accounts;
mod data;
mod state;

pub use accounts::*;
pub use data::*;
pub use state::*;
