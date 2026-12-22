//! The network as a port: the kit's DAV transport, named for this app.

pub use spectra_dav::http::*;

pub fn system_transport() -> Transport {
    spectra_dav::system_transport("Spectra contacts")
}
