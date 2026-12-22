//! What the contacts service and its clients share (Mail, the window, the
//! CLI): wire types, config, the socket protocol, paths and how the
//! service is started.

pub mod accounts;
pub mod config;
pub mod launch;
pub mod model;
pub mod paths;
pub mod protocol;

pub use config::Config;
