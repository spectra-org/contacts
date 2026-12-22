//! Checks of the contacts config: names, addresses and ranges.

use anyhow::{anyhow, bail};

use super::Config;

/// Letters, digits, `.`, `_`, `-`; 1-64. Names go into the keyring and logs.
pub fn valid_name(n: &str) -> bool {
    (1..=64).contains(&n.len())
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// `https://`, or `http://` to this machine only (basic auth in the clear
/// must not cross a network).
pub fn check_url(url: &str) -> Result<(), String> {
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err("must start with https://".into());
    };
    let host = host_of(rest);
    if host.is_empty() {
        return Err("has no host".into());
    }
    match scheme {
        "https" => Ok(()),
        "http" if matches!(host, "127.0.0.1" | "localhost" | "[::1]") => Ok(()),
        "http" => Err("must be https:// (plain http only to localhost)".into()),
        _ => Err("must start with https://".into()),
    }
}

fn host_of(rest: &str) -> &str {
    let h = rest.split(['/', '?', '#']).next().unwrap_or("");
    let h = h.rsplit_once('@').map_or(h, |(_, h)| h);
    if h.starts_with('[') {
        return h.split_inclusive(']').next().unwrap_or("");
    }
    h.split(':').next().unwrap_or("")
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        self.validate_inner().map_err(|e| anyhow!("contacts: {e}"))
    }

    fn validate_inner(&self) -> anyhow::Result<()> {
        if !(5..=240).contains(&self.refresh_min) {
            bail!("refresh_min must be 5-240, got {}", self.refresh_min);
        }
        for (i, a) in self.accounts.iter().enumerate() {
            if !valid_name(&a.name) {
                bail!(
                    "accounts[{i}]: name {:?}: letters, digits, . _ - only",
                    a.name
                );
            }
            check_url(&a.url).map_err(|e| anyhow!("accounts.{}: url {e}", a.name))?;
            if a.password_file.is_some() && a.password_command.is_some() {
                bail!(
                    "accounts.{}: password_file or password_command, not both",
                    a.name
                );
            }
            if self.accounts[..i].iter().any(|b| b.name == a.name) {
                bail!("accounts: {:?} twice", a.name);
            }
        }
        Ok(())
    }
}
