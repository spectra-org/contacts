//! The service's own bus: what the contacts loop (`run`) hears and says.
//! The socket server (`service`) turns client lines into these; a host's
//! privacy comes in as `Sharing`. Broadcast, capacity 256.

use std::sync::Arc;

use spectra_contacts_core::model::ContactsInfo;
use spectra_rt::sync::broadcast;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Sharing(bool),
    ContactsInfoChanged(Arc<ContactsInfo>),
    AccountsChanged(Arc<crate::accounts::AccountsState>),
    /// Sync every account now.
    ContactsSync,
    /// The contacts or groups changed: clients ask again.
    DataChanged,
}

#[derive(Clone)]
pub struct Bus {
    tx: broadcast::Sender<Event>,
}

impl Bus {
    pub fn new() -> Bus {
        let (tx, _) = broadcast::channel(256);
        Bus { tx }
    }

    pub fn publish(&self, event: Event) {
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}
