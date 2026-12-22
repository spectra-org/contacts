//! What the CLI prints. Names and addresses only on the user's own
//! terminal, for the lookups they asked.

use std::fmt::Write;

use spectra_contacts_core::model::{Completion, ContactRow, ContactsInfo, Expanded, Group};

/// Why nothing syncs, when nothing can.
pub fn off_note(c: &ContactsInfo) -> Option<&'static str> {
    if !c.enable {
        Some("contacts is off (enable = false in the config)")
    } else if c.accounts.is_empty() {
        Some("no account yet: add one in the window or with `spectra-contacts login <url>`")
    } else {
        None
    }
}

fn account_line(out: &mut String, a: &spectra_contacts_core::model::ContactsAccountInfo) {
    let err = a
        .error
        .as_deref()
        .map(|e| format!(" ({e})"))
        .unwrap_or_default();
    let _ = writeln!(out, "{}: {}{err}", a.name, a.status);
}

pub fn format_status(c: &ContactsInfo) -> String {
    if let Some(n) = off_note(c) {
        return format!("{n}\n");
    }
    let mut out = String::new();
    for a in &c.accounts {
        account_line(&mut out, a);
    }
    let _ = writeln!(out, "{} contacts, {} groups", c.contacts, c.groups);
    out
}

pub fn format_list(c: &ContactsInfo) -> String {
    if let Some(n) = off_note(c) {
        return format!("{n}\n");
    }
    let mut out = String::new();
    for a in &c.accounts {
        account_line(&mut out, a);
        for b in &a.books {
            let ro = if b.writable { "" } else { ", read-only" };
            let _ = writeln!(
                out,
                "  {}  {} ({} contacts, {} groups{ro})",
                b.id, b.name, b.contacts, b.groups
            );
        }
    }
    out
}

pub fn format_rows(rows: &[ContactRow]) -> String {
    rows.iter()
        .map(|r| {
            let second = if r.email.is_empty() {
                &r.phone
            } else {
                &r.email
            };
            format!("{}  {}  [{}]\n", r.name, second, r.id)
        })
        .collect()
}

pub fn format_groups(gs: &[Group]) -> String {
    gs.iter()
        .map(|g| {
            format!(
                "{}  {} members, {} with email  ({})  [{}]\n",
                g.name,
                g.members.len(),
                g.with_email,
                g.source,
                g.id
            )
        })
        .collect()
}

pub fn format_expanded(x: &Expanded) -> String {
    let mut out = String::new();
    for a in &x.addresses {
        let _ = writeln!(out, "{} <{}>", a.name, a.email);
    }
    for s in &x.skipped {
        let _ = writeln!(out, "# {}: {}", s.name, s.reason);
    }
    out
}

pub fn format_completions(items: &[Completion]) -> String {
    items
        .iter()
        .map(|c| match c {
            Completion::Group {
                name,
                members,
                with_email,
                id,
                ..
            } => {
                format!("group {name}  {with_email} of {members}  [{id}]\n")
            }
            Completion::Contact { name, email, .. } => format!("{name} <{email}>\n"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_contacts_core::model::{Address, ContactsAccountInfo, Skipped};

    #[test]
    fn status_and_expansion_read_plainly() {
        let mut c = ContactsInfo {
            enable: true,
            ..Default::default()
        };
        assert!(format_status(&c).contains("no account"));
        c.accounts.push(ContactsAccountInfo {
            name: "nc".into(),
            status: "error".into(),
            error: Some("auth".into()),
            ..Default::default()
        });
        c.contacts = 6;
        assert_eq!(
            format_status(&c),
            "nc: error (auth)\n6 contacts, 0 groups\n"
        );
        let x = Expanded {
            addresses: vec![Address {
                id: "i".into(),
                name: "Ana".into(),
                email: "a@x.example".into(),
            }],
            skipped: vec![Skipped {
                id: "o".into(),
                name: "Oma".into(),
                reason: "no_email".into(),
            }],
            ..Default::default()
        };
        assert_eq!(format_expanded(&x), "Ana <a@x.example>\n# Oma: no_email\n");
    }
}
