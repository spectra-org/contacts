//! The contacts domain: vCards, what they mean, groups in the three forms
//! servers store them, and the in-memory index the service answers from.

pub mod address;
pub mod card;
pub mod complete;
pub mod duplicates;
pub mod groups;
pub mod index;
pub mod lookup;
pub mod merge;
pub mod photo;
pub mod vcard;

pub use index::{Entry, Index};
