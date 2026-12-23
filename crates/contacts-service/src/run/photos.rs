//! The photos at each reload: inline ones made into thumbnails when they
//! have none yet, every card given its thumbnail's path, the thumbnails no
//! card has any more removed.

use std::collections::HashSet;

use super::Worker;
use crate::domain::Entry;
use crate::domain::photo::{self, Photo};

impl Worker {
    pub(super) fn attach_photos(&mut self, entries: &mut [Entry]) {
        let mut keep = HashSet::new();
        for e in entries.iter_mut() {
            let Some(key) = photo::key(&e.card, e.etag.as_deref()) else {
                continue;
            };
            keep.insert(key.clone());
            let path = match self.photos.have(&key) {
                Some(p) => Some(p),
                None if self.failed_photos.contains(&key) => None,
                None => match photo::photo(&e.card) {
                    Some(Photo::Data(b)) => {
                        let p = self.photos.put(&key, &b);
                        if p.is_none() {
                            self.failed_photos.insert(key);
                        }
                        p
                    }
                    // Linked ones come with the sync (`sync_photos`).
                    _ => None,
                },
            };
            e.photo = path.map(|p| p.to_string_lossy().into_owned());
        }
        self.photos.retain(&keep);
    }
}
