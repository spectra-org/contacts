//! Duplicates on the wire (C6): the suggestions, what a merge would give,
//! and the choices sent back.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Cards that look like one person.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Duplicate {
    pub ids: Vec<String>,
    /// `email`, `phone`, `name`.
    pub reasons: Vec<String>,
    pub cards: Vec<MergeCard>,
}

/// One card of a suggestion or a merge.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeCard {
    pub id: String,
    pub name: String,
    /// `<account>/<book>`.
    pub book: String,
    #[serde(default)]
    pub photo: String,
    #[serde(default)]
    pub etag: Option<String>,
}

/// A single value the cards disagree on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeField {
    /// `name`, `org`, `photo`, …
    pub key: String,
    pub label: String,
    pub options: Vec<MergeOption>,
    /// The card whose value is taken.
    pub chosen: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeOption {
    pub from: String,
    /// The value as text; for a picture the thumbnail's path.
    pub value: String,
}

/// A list value the result keeps (once, however many cards have it).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeItem {
    /// Sent back in `drop` to leave it out.
    pub key: String,
    pub label: String,
    pub value: String,
    pub from: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergePreview {
    /// The card that stays.
    pub keep: String,
    /// The result's name.
    pub name: String,
    pub cards: Vec<MergeCard>,
    pub fields: Vec<MergeField>,
    pub items: Vec<MergeItem>,
}

/// What the user chose.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeChoices {
    /// Field key → the card whose value is taken (else the preview's).
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// Item keys left out.
    #[serde(default)]
    pub drop: Vec<String>,
}
