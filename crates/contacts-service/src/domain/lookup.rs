//! Which addresses belong to a contact (C3, Mail's names, photos and
//! contact card): one per address, the contact that prefers it first, else
//! the first by name. Only the known ones come back.

use std::collections::HashMap;

use spectra_contacts_core::model::Found;
use spectra_contacts_core::protocol::LOOKUP_MAX;

use super::card;
use super::index::Index;

impl Index {
    pub fn lookup(&self, addresses: &[String]) -> Vec<Found> {
        // address → (prefers it, the entry's position: by name).
        let mut best: HashMap<String, (bool, usize)> = HashMap::new();
        for (i, e) in self.entries.iter().enumerate() {
            if e.is_group() {
                continue;
            }
            let pref = card::preferred_email(&e.card).map(|p| p.to_lowercase());
            for l in card::emails(&e.card) {
                let a = l.value.trim().to_lowercase();
                let mine = (pref.as_deref() == Some(a.as_str()), i);
                let keep = best
                    .get(&a)
                    .is_none_or(|old| (!mine.0, mine.1) < (!old.0, old.1));
                if keep {
                    best.insert(a, mine);
                }
            }
        }
        let mut out: Vec<Found> = Vec::new();
        for a in addresses.iter().take(LOOKUP_MAX) {
            let a = a.trim().to_lowercase();
            if out.iter().any(|f| f.address == a) {
                continue;
            }
            let Some(&(_, i)) = best.get(&a) else {
                continue;
            };
            let e = &self.entries[i];
            out.push(Found {
                address: a,
                id: e.id.clone(),
                name: card::display_name(&e.card),
                company: e.card.parts("ORG").into_iter().next().unwrap_or_default(),
                photo: e.photo.clone().unwrap_or_default(),
                book: e.book.clone(),
                writable: e.writable,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::index::tests::fixture;

    #[test]
    fn known_addresses_any_case_the_preferring_contact_first() {
        let ix = fixture();
        let asked = |a: &[&str]| ix.lookup(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let f = asked(&[
            "ANA@work.example",
            "nobody@example.org",
            "tomas@example.org",
            "Ben@example.org",
        ]);
        let got: Vec<(&str, &str)> = f
            .iter()
            .map(|f| (f.address.as_str(), f.name.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("ana@work.example", "Ana Souza"),
                ("tomas@example.org", "Tomás Souza"),
                ("ben@example.org", "Ben Okafor")
            ],
            "Tomás has ana@work too, Ana prefers it; unknown left out"
        );
        assert_eq!(f[2].company, "Acme");
        assert_eq!(f[0].book, "nc/contacts");
        assert!(f[0].writable);
        let many: Vec<String> = (0..300)
            .map(|i| format!("x{i}@example.org"))
            .chain(["bea@example.org".into()])
            .collect();
        assert!(ix.lookup(&many).is_empty(), "at most 200 asked");
    }
}
