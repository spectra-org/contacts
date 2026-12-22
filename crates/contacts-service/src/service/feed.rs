//! `state.contacts` as clients get it: the loop's part and the accounts
//! page's, composed.

use std::sync::Arc;

use spectra_contacts_core::model::ContactsInfo;
use spectra_rt::sync::broadcast::error::RecvError;
use spectra_rt::sync::watch as wch;

use crate::accounts::{AccountsState, compose};
use crate::hub::{Bus, Event};

fn put(tx: &wch::Sender<ContactsInfo>, i: ContactsInfo) {
    tx.send_if_modified(|old| {
        let changed = *old != i;
        if changed {
            *old = i;
        }
        changed
    });
}

pub fn feed(bus: &Bus) -> wch::Receiver<ContactsInfo> {
    let mut rx = bus.subscribe();
    let (info_tx, info) = wch::channel(ContactsInfo::default());
    spectra_rt::spawn(async move {
        let mut loop_info = ContactsInfo::default();
        let mut acc = Arc::new(AccountsState::default());
        loop {
            match rx.recv().await {
                Ok(Event::ContactsInfoChanged(i)) => {
                    loop_info = (*i).clone();
                    put(&info_tx, compose(&loop_info, &acc));
                }
                Ok(Event::AccountsChanged(a)) => {
                    acc = a;
                    put(&info_tx, compose(&loop_info, &acc));
                }
                Ok(_) => {}
                Err(RecvError::Lagged(n)) => eprintln!("contacts: feed lagged, skipped {n}"),
                Err(RecvError::Closed) => return,
            }
        }
    });
    info
}
