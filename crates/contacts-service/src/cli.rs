//! `spectra-contacts`: the service and its command line. Arguments are
//! read by hand (a handful of words, as `spectra-music`).

mod app;
mod control;
mod format;
mod login;

use anyhow::{Context, bail};
use spectra_contacts_core::paths;
use spectra_contacts_core::protocol::{ClientMsg, ServerMsg};

pub use format::{format_list, format_status};

pub const USAGE: &str = "\
spectra-contacts: Spectra's contacts (CardDAV) and its service

usage: spectra-contacts <command>
  serve                    run the service (clients start it)
  app [open|toggle|close|quit] [--contact <id>] [--qs <path>] [--shell-dir <dir>]
                           the contacts window (--contact: on that contact)
  login <url> [--name <n>] log in to a Nextcloud in the browser; stores an
                           app password in the keyring (default name
                           nextcloud) and adds the account to the app
  logout <name>            delete an account's app password from the keyring
  list                     accounts and their address books (the ids for
                           [accounts.books])
  sync                     sync every account now and wait for it
  status                   how the last syncs went
  search [<words>]         contacts matching every word
  groups                   every group, whatever form the server keeps
  expand <group id>        a group's addresses (each one's preferred)
  complete <words>         what Mail's address field would offer
  quit                     stop the service
  config check <file>      load a contacts.toml as the service would (exit 1 if not)
  restart                  stop it and start a new one

config: SPECTRA_CONTACTS_CONFIG, else ~/.config/spectra/contacts.toml, else
the [contacts] table of Spectra's ~/.config/spectra/config.toml
";

#[derive(Debug, PartialEq)]
pub enum Cmd {
    Serve,
    /// The window; `contact`: opened on that contact (Mail's Open in Contacts).
    App {
        args: spectra_qsapp::Args,
        contact: Option<String>,
    },
    Login {
        url: String,
        name: String,
    },
    Logout {
        name: String,
    },
    List,
    Sync,
    Status,
    Search(String),
    Groups,
    Expand(String),
    Complete(String),
    Quit,
    Restart,
    /// `config check <file>`: loads a contacts.toml as the service would.
    ConfigCheck(std::path::PathBuf),
    Help,
}

pub fn parse(args: Vec<String>) -> anyhow::Result<Cmd> {
    let mut it = args.into_iter();
    let Some(cmd) = it.next() else {
        return Ok(Cmd::Help);
    };
    let c = match cmd.as_str() {
        "-h" | "--help" | "help" => Cmd::Help,
        "serve" => Cmd::Serve,
        "app" => {
            let (mut rest, mut contact) = (Vec::new(), None);
            while let Some(w) = it.next() {
                if w == "--contact" {
                    contact = Some(it.next().context("--contact needs a contact id")?);
                } else {
                    rest.push(w);
                }
            }
            Cmd::App {
                args: spectra_qsapp::Args::parse(rest)?,
                contact,
            }
        }
        "login" => {
            let mut url = None;
            let mut name = "nextcloud".to_string();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--name" => name = it.next().context("--name needs a value")?,
                    s if s.starts_with('-') => bail!("login: unknown option {s}"),
                    _ if url.is_none() => url = Some(a),
                    _ => bail!("login: one address only"),
                }
            }
            Cmd::Login {
                url: url.context("login needs the Nextcloud address")?,
                name,
            }
        }
        "logout" => Cmd::Logout {
            name: it.next().context("logout needs the account name")?,
        },
        "list" => Cmd::List,
        "sync" => Cmd::Sync,
        "status" => Cmd::Status,
        "search" => Cmd::Search(it.by_ref().collect::<Vec<_>>().join(" ")),
        "groups" => Cmd::Groups,
        "expand" => Cmd::Expand(
            it.next()
                .context("expand needs a group id (see `groups`)")?,
        ),
        "complete" => {
            let q = it.by_ref().collect::<Vec<_>>().join(" ");
            if q.trim().is_empty() {
                bail!("complete needs some letters");
            }
            Cmd::Complete(q)
        }
        "config" => {
            if it.next().as_deref() != Some("check") {
                bail!("config: usage: config check <file>");
            }
            Cmd::ConfigCheck(it.next().context("config check needs a file")?.into())
        }
        "quit" => Cmd::Quit,
        "restart" => Cmd::Restart,
        other => bail!("unknown command {other:?}\n\n{USAGE}"),
    };
    if let Some(extra) = it.next() {
        bail!("{cmd}: unexpected {extra:?}");
    }
    Ok(c)
}

pub fn socket() -> anyhow::Result<std::path::PathBuf> {
    paths::socket(&paths::env).context("XDG_RUNTIME_DIR is unset (or set SPECTRA_SOCKET)")
}

pub async fn run(cmd: Cmd) -> anyhow::Result<()> {
    let req = || "cli".to_string();
    match cmd {
        Cmd::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Cmd::Serve => bail!("serve runs in main"),
        Cmd::ConfigCheck(path) => {
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("read {}", path.display()))?;
            spectra_contacts_core::config::file::parse_contacts_toml(&text)?;
            println!("{}: ok", path.display());
            Ok(())
        }
        Cmd::App { args, contact } => app::run(args, contact),
        Cmd::Login { url, name } => login::login(&url, &name).await,
        Cmd::Logout { name } => login::logout(&name).await,
        Cmd::List => control::list().await,
        Cmd::Sync => control::sync().await,
        Cmd::Status => control::status().await,
        Cmd::Search(query) => {
            let rows = control::ask(
                ClientMsg::List {
                    req: req(),
                    book: None,
                    group: None,
                    query,
                },
                |m| match m {
                    ServerMsg::Contacts { contacts, .. } => Some(contacts),
                    _ => None,
                },
            )
            .await?;
            print!("{}", format::format_rows(&rows));
            Ok(())
        }
        Cmd::Groups => {
            let g = control::ask(ClientMsg::Groups { req: req() }, |m| match m {
                ServerMsg::Groups { groups, .. } => Some(groups),
                _ => None,
            })
            .await?;
            print!("{}", format::format_groups(&g));
            Ok(())
        }
        Cmd::Expand(group) => {
            let x = control::ask(
                ClientMsg::Expand {
                    req: req(),
                    group: group.clone(),
                },
                |m| match m {
                    ServerMsg::Expanded { expanded, .. } => Some(expanded),
                    _ => None,
                },
            )
            .await?
            .with_context(|| format!("no group {group:?} (see `groups`)"))?;
            print!("{}", format::format_expanded(&x));
            Ok(())
        }
        Cmd::Complete(query) => {
            let items = control::ask(
                ClientMsg::Complete {
                    req: req(),
                    query,
                    limit: Some(20),
                },
                |m| match m {
                    ServerMsg::Completions { items, .. } => Some(items),
                    _ => None,
                },
            )
            .await?;
            print!("{}", format::format_completions(&items));
            Ok(())
        }
        Cmd::Quit => control::quit().await,
        Cmd::Restart => control::restart().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(a: &[&str]) -> anyhow::Result<Cmd> {
        parse(a.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn config_check_parses() {
        assert_eq!(
            p(&["config", "check", "a.toml"]).unwrap(),
            Cmd::ConfigCheck("a.toml".into())
        );
        assert!(p(&["config", "check"]).is_err());
        assert!(p(&["config", "other", "a.toml"]).is_err());
    }

    #[test]
    fn commands_parse() {
        assert_eq!(p(&[]).unwrap(), Cmd::Help);
        assert_eq!(
            p(&["search", "ana", "souza"]).unwrap(),
            Cmd::Search("ana souza".into())
        );
        assert_eq!(p(&["search"]).unwrap(), Cmd::Search(String::new()));
        assert_eq!(
            p(&["expand", "cat:nc/contacts:Family"]).unwrap(),
            Cmd::Expand("cat:nc/contacts:Family".into())
        );
        assert_eq!(
            p(&["login", "https://c.example", "--name", "work"]).unwrap(),
            Cmd::Login {
                url: "https://c.example".into(),
                name: "work".into()
            }
        );
        for sub in [
            "list", "sync", "status", "groups", "quit", "restart", "serve",
        ] {
            assert!(p(&[sub]).is_ok(), "{sub}");
        }
        assert!(p(&["complete"]).is_err());
        assert!(p(&["expand"]).is_err());
        assert!(p(&["status", "x"]).is_err());
        assert!(p(&["dance"]).is_err());
    }

    #[test]
    fn app_on_a_contact() {
        let Cmd::App { args, contact } =
            p(&["app", "--contact", "cloud/contacts/ana.vcf", "--qs", "/q"]).unwrap()
        else {
            panic!()
        };
        assert_eq!(contact.as_deref(), Some("cloud/contacts/ana.vcf"));
        assert_eq!(args.qs.as_deref(), Some(std::path::Path::new("/q")));
        assert!(p(&["app", "--contact"]).is_err());
        assert!(matches!(
            p(&["app"]).unwrap(),
            Cmd::App { contact: None, .. }
        ));
    }
}
