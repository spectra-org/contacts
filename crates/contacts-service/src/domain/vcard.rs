//! vCard 3 and 4 (RFC 2426, 6350) as lines: read, change a few properties,
//! write back. Every property the app does not know stays as it came, so a
//! save never drops what another client stored (photos, custom fields).

use std::fmt::Write;

/// One content line: `group.NAME;PARAM=a,b:value` (value still escaped).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prop {
    pub group: Option<String>,
    /// Upper case.
    pub name: String,
    /// Names upper case, values as written (quotes removed).
    pub params: Vec<(String, Vec<String>)>,
    pub value: String,
}

impl Prop {
    pub fn new(name: &str, value: String) -> Self {
        Self {
            group: None,
            name: name.into(),
            params: Vec::new(),
            value,
        }
    }

    /// A parameter's values (empty when absent).
    pub fn param(&self, name: &str) -> Vec<&str> {
        self.params
            .iter()
            .filter(|(n, _)| n == name)
            .flat_map(|(_, v)| v.iter().flat_map(|v| v.split(',')))
            .collect()
    }

    pub fn text(&self) -> String {
        unescape(&self.value)
    }
}

/// A card: its properties between BEGIN and END, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub props: Vec<Prop>,
}

impl Card {
    pub fn new(uid: &str, version: &str) -> Self {
        Self {
            props: vec![
                Prop::new("VERSION", version.into()),
                Prop::new("UID", escape(uid)),
            ],
        }
    }

    /// The first VCARD in `text`; `None` when there is none.
    pub fn parse(text: &str) -> Option<Self> {
        let mut props = Vec::new();
        let mut inside = false;
        for l in unfold(text) {
            if l.trim().is_empty() {
                continue;
            }
            let Some(p) = parse_line(&l) else { continue };
            match (p.name.as_str(), p.value.to_ascii_uppercase().as_str()) {
                ("BEGIN", "VCARD") if !inside => inside = true,
                ("END", "VCARD") if inside => return Some(Self { props }),
                _ if inside => props.push(p),
                _ => {}
            }
        }
        None
    }

    pub fn write(&self) -> String {
        let mut out = String::from("BEGIN:VCARD\r\n");
        for p in &self.props {
            fold(&mut out, &write_line(p));
        }
        out.push_str("END:VCARD\r\n");
        out
    }

    pub fn first(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.name == name)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Prop> + 'a {
        self.props.iter().filter(move |p| p.name == name)
    }

    pub fn version(&self) -> &str {
        self.first("VERSION").map_or("3.0", |p| p.value.as_str())
    }

    pub fn uid(&self) -> String {
        self.text("UID").unwrap_or_default()
    }

    pub fn text(&self, name: &str) -> Option<String> {
        self.first(name).map(Prop::text)
    }

    /// A list value (CATEGORIES): split on unescaped commas, empty ones out.
    pub fn list(&self, name: &str) -> Vec<String> {
        self.all(name)
            .flat_map(|p| split(&p.value, ','))
            .map(|s| unescape(&s).trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// A structured value (N, ADR): split on unescaped semicolons.
    pub fn parts(&self, name: &str) -> Vec<String> {
        self.first(name)
            .map(|p| split(&p.value, ';').iter().map(|s| unescape(s)).collect())
            .unwrap_or_default()
    }

    pub fn remove(&mut self, name: &str) {
        self.props.retain(|p| p.name != name);
    }

    /// Replaces the first `name` (keeping its params) or adds one.
    pub fn set_raw(&mut self, name: &str, value: String) {
        match self.props.iter_mut().find(|p| p.name == name) {
            Some(p) => p.value = value,
            None => self.props.push(Prop::new(name, value)),
        }
    }

    pub fn set_text(&mut self, name: &str, v: &str) {
        self.set_raw(name, escape(v));
    }

    pub fn set_list(&mut self, name: &str, v: &[String]) {
        self.remove(name);
        if !v.is_empty() {
            let l: Vec<String> = v.iter().map(|s| escape(s)).collect();
            self.props.push(Prop::new(name, l.join(",")));
        }
    }

    pub fn set_parts(&mut self, name: &str, v: &[String]) {
        let l: Vec<String> = v.iter().map(|s| escape(s)).collect();
        self.set_raw(name, l.join(";"));
    }
}

fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let l = raw.strip_suffix('\r').unwrap_or(raw);
        match (l.strip_prefix([' ', '\t']), out.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => out.push(l.to_string()),
        }
    }
    out
}

/// Splits on `sep` outside double quotes (params) or not escaped (values).
fn split(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut esc = false;
    for c in s.chars() {
        if esc {
            out.last_mut().unwrap().extend(['\\', c]);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == sep {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
    }
    if esc {
        out.last_mut().unwrap().push('\\');
    }
    out
}

fn parse_line(l: &str) -> Option<Prop> {
    let mut quoted = false;
    let colon = l.char_indices().find_map(|(i, c)| {
        if c == '"' {
            quoted = !quoted;
        }
        (c == ':' && !quoted).then_some(i)
    })?;
    let (head, value) = (&l[..colon], &l[colon + 1..]);
    let mut parts = split_params(head).into_iter();
    let name = parts.next()?;
    let (group, name) = match name.rsplit_once('.') {
        Some((g, n)) => (Some(g.to_string()), n),
        None => (None, name.as_str()),
    };
    let params = parts
        .map(|p| {
            let (n, v) = p.split_once('=').unwrap_or(("TYPE", &p));
            let vals = split_quoted(v, ',');
            (n.to_ascii_uppercase(), vals)
        })
        .collect();
    Some(Prop {
        group,
        name: name.to_ascii_uppercase(),
        params,
        value: value.to_string(),
    })
}

fn split_params(head: &str) -> Vec<String> {
    split_quoted_keep(head, ';')
}

fn split_quoted_keep(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for c in s.chars() {
        if c == '"' {
            quoted = !quoted;
            out.last_mut().unwrap().push(c);
        } else if c == sep && !quoted {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
    }
    out
}

fn split_quoted(s: &str, sep: char) -> Vec<String> {
    split_quoted_keep(s, sep)
        .into_iter()
        .map(|v| v.trim_matches('"').to_string())
        .collect()
}

fn write_line(p: &Prop) -> String {
    let mut s = String::new();
    if let Some(g) = &p.group {
        let _ = write!(s, "{g}.");
    }
    s.push_str(&p.name);
    for (n, vals) in &p.params {
        let v: Vec<String> = vals
            .iter()
            .map(|v| {
                if v.contains([',', ';', ':']) {
                    format!("\"{v}\"")
                } else {
                    v.clone()
                }
            })
            .collect();
        let _ = write!(s, ";{n}={}", v.join(","));
    }
    s.push(':');
    s.push_str(&p.value);
    s
}

/// Lines of at most 75 octets, never inside a character.
fn fold(out: &mut String, line: &str) {
    let mut width = 0;
    for c in line.chars() {
        if width + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += c.len_utf8();
    }
    out.push_str("\r\n");
}

pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            ',' => o.push_str("\\,"),
            ';' => o.push_str("\\;"),
            '\r' => {}
            c => o.push(c),
        }
    }
    o
}

pub fn unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('n' | 'N') => o.push('\n'),
            Some(c) => o.push(c),
            None => o.push('\\'),
        }
    }
    o
}

#[cfg(test)]
mod tests;
