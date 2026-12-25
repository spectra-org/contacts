//! The chooser port on the XDG desktop portal's file chooser (the kit's
//! `spectra-portal`): whichever backend the session's portal config names
//! shows it.

use spectra_portal::{Ask, Picked, uri};
use spectra_rt::BoxFuture;

use crate::ports::{Chooser, Chosen};

pub struct Portal;

impl Chooser for Portal {
    fn pick(&self) -> BoxFuture<'_, Result<Chosen, String>> {
        Box::pin(async {
            let conn = zbus::Connection::session()
                .await
                .map_err(|e| format!("file chooser: {e}"))?;
            let ask = Ask {
                title: "Choose a picture".into(),
                ..Ask::default()
            };
            match spectra_portal::pick(&conn, &ask).await {
                Ok(Picked::Uris(u)) => Ok(u
                    .iter()
                    .find_map(|u| uri::path(u))
                    .map_or(Chosen::Cancelled, Chosen::File)),
                Ok(Picked::Cancelled) => Ok(Chosen::Cancelled),
                Err(e) if e.unavailable() => Ok(Chosen::Unavailable),
                Err(e) => Err(e.to_string()),
            }
        })
    }
}
