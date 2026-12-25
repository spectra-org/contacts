//! The ports' adapters: CardDAV over the kit's `spectra-dav`, the store in
//! SQLite, the photos' thumbnails.

pub mod carddav;
pub mod merged;
pub mod photos;
pub mod portal;
pub mod sqlite;
