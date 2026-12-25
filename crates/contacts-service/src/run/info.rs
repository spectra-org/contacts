//! `state.contacts` from the loop: accounts with their books and counts,
//! never a name or an address.

use std::sync::Arc;

use spectra_contacts_core::config::Sharing;
use spectra_contacts_core::model::{BookInfo, ContactsInfo};

use super::Worker;
use crate::hub::Event;

impl Worker {
    pub(crate) fn info(&self) -> ContactsInfo {
        let ix = self.data.index();
        let groups = ix.groups();
        let books = self.db.books().unwrap_or_default();
        let mut accounts = self.accounts.clone();
        for a in &mut accounts {
            a.books = books
                .iter()
                .filter(|b| b.account == a.name)
                .map(|b| BookInfo {
                    key: b.key.clone(),
                    account: b.account.clone(),
                    id: b.id.clone(),
                    name: b.name.clone(),
                    contacts: ix.people().filter(|e| e.book == b.key).count() as u32,
                    groups: groups.iter().filter(|g| g.book == b.key).count() as u32,
                    writable: b.writable,
                    enabled: true,
                })
                .chain(
                    self.hidden
                        .iter()
                        .filter(|b| b.account == a.name)
                        .map(|b| BookInfo {
                            key: b.key.clone(),
                            account: b.account.clone(),
                            id: b.id.clone(),
                            name: b.name.clone(),
                            writable: b.writable,
                            enabled: false,
                            ..Default::default()
                        }),
                )
                .collect();
        }
        ContactsInfo {
            enable: self.cfg.enable,
            sharing: self.sharing,
            private: if self.sharing && self.cfg.sharing == Sharing::Initials {
                "initials"
            } else {
                "none"
            }
            .into(),
            decorations: self.cfg.decorations.as_str().into(),
            accounts,
            contacts: ix.people().count() as u32,
            groups: groups.len() as u32,
            duplicates: self.data.duplicates().len() as u32,
            signin: None,
            check: None,
        }
    }

    pub(crate) fn publish(&self) {
        self.bus
            .publish(Event::ContactsInfoChanged(Arc::new(self.info())));
    }
}
