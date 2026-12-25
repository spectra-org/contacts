//! The suggestions as clients get them, the "not the same" answers, and
//! what a merge checks and keeps before its writes.

use spectra_contacts_core::model::{Duplicate, MergeChoices};

use super::Worker;
use crate::adapters::merged;
use crate::domain::Index;
use crate::domain::duplicates::{self, Reason};
use crate::domain::groups::edit::{Refused, Write};
use crate::domain::merge;

/// The merge of `ids` as the user saw it (`etags`, in the same order).
pub fn checked(
    ix: &Index,
    ids: &[String],
    etags: &[Option<String>],
    choices: &MergeChoices,
) -> Result<Vec<Write>, Refused> {
    let changed = ids
        .iter()
        .zip(etags)
        .any(|(id, etag)| ix.get(id).is_some_and(|e| e.etag != *etag));
    if changed {
        return Err("conflict");
    }
    merge::plan(ix, ids, choices)
}

impl Worker {
    pub(super) fn suggestions(&self, ix: &Index) -> Vec<Duplicate> {
        if !self.cfg.duplicates {
            return Vec::new();
        }
        duplicates::find(ix, &self.not_same)
            .into_iter()
            .map(|s| Duplicate {
                cards: s
                    .ids
                    .iter()
                    .filter_map(|id| ix.get(id))
                    .map(merge::card_of)
                    .collect(),
                reasons: s
                    .reasons
                    .iter()
                    .map(|r| {
                        match r {
                            Reason::Email => "email",
                            Reason::Phone => "phone",
                            Reason::Name => "name",
                        }
                        .to_string()
                    })
                    .collect(),
                ids: s.ids,
            })
            .collect()
    }

    /// Never suggest any two of `ids` together again.
    pub(super) fn not_same(&mut self, ids: &[String]) -> Result<(), &'static str> {
        let ix = self.data.index();
        let cards: Vec<_> = ids.iter().filter_map(|id| ix.get(id)).collect();
        if cards.len() < 2 {
            return Err("not_found");
        }
        for (n, a) in cards.iter().enumerate() {
            for b in &cards[n + 1..] {
                self.not_same.insert(duplicates::pair(a, b));
            }
        }
        merged::save_dismissed(&self.dir, &self.not_same).map_err(|_| "store")?;
        self.reload();
        Ok(())
    }

    /// The cards of a merge as they are, before anything is written.
    pub(super) fn keep_originals(&self, ix: &Index, ids: &[String]) -> Result<(), &'static str> {
        let cards: Vec<String> = ids
            .iter()
            .filter_map(|id| ix.get(id))
            .map(|e| e.card.write())
            .collect();
        merged::keep(&self.dir, (self.deps.clock)(), &cards).map_err(|_| "store")
    }
}
