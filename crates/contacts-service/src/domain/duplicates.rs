//! Which cards look like one person: the same email, the same number (with
//! compatible names, so a family's landline does not count) or the same
//! name. Only suggests; nothing here changes a card.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::card;
use super::index::{Entry, Index, fold};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    Email,
    Phone,
    Name,
}

/// Cards to look at together (their ids, in the index's order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub ids: Vec<String>,
    pub reasons: Vec<Reason>,
}

/// A number as far as it can be read without knowing the country.
#[derive(Debug, PartialEq, Eq)]
enum Number {
    /// `+…` or `00…`: the country code and the rest.
    International(String),
    /// Without its trunk `0`.
    National(String),
}

fn number(s: &str) -> Option<Number> {
    let s = s.trim().replace("(0)", "");
    let digits: String = s.chars().filter(char::is_ascii_digit).collect();
    let n = if s.starts_with('+') {
        Number::International(digits)
    } else if let Some(d) = digits.strip_prefix("00") {
        Number::International(d.into())
    } else {
        Number::National(digits.strip_prefix('0').unwrap_or(&digits).into())
    };
    let (Number::International(d) | Number::National(d)) = &n;
    (d.len() >= 6).then_some(n)
}

fn same_number(a: &Number, b: &Number) -> bool {
    use Number::{International, National};
    match (a, b) {
        (International(a), International(b)) | (National(a), National(b)) => a == b,
        (International(i), National(n)) | (National(n), International(i)) => i
            .strip_suffix(n.as_str())
            .is_some_and(|code| (1..=3).contains(&code.len())),
    }
}

/// Whether two numbers, as written, are one.
pub fn same_phone(a: &str, b: &str) -> bool {
    matches!((number(a), number(b)), (Some(a), Some(b)) if same_number(&a, &b))
}

/// What a card is compared by.
struct Keys<'a> {
    entry: &'a Entry,
    words: BTreeSet<String>,
    emails: Vec<String>,
    numbers: Vec<Number>,
}

impl<'a> Keys<'a> {
    fn new(entry: &'a Entry) -> Self {
        let c = &entry.card;
        let words = fold(&card::display_name(c))
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        let emails = c
            .all("EMAIL")
            .map(|p| p.text().trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        let numbers = card::phones(c)
            .iter()
            .filter_map(|p| number(p.value.trim_start_matches("tel:")))
            .collect();
        Self {
            entry,
            words,
            emails,
            numbers,
        }
    }

    fn bare(&self) -> bool {
        self.emails.is_empty() && self.numbers.is_empty()
    }
}

/// Two cards' reasons to be one person; none for two different ones.
fn reasons(a: &Keys, b: &Keys) -> Vec<Reason> {
    let mut out = Vec::new();
    if a.emails.iter().any(|e| b.emails.contains(e)) {
        out.push(Reason::Email);
    }
    let fits = a.words.is_subset(&b.words) || b.words.is_subset(&a.words);
    if fits
        && a.numbers
            .iter()
            .any(|x| b.numbers.iter().any(|y| same_number(x, y)))
    {
        out.push(Reason::Phone);
    }
    // One word ("Mum") says little unless a card has nothing else.
    if !a.words.is_empty() && a.words == b.words && (a.words.len() > 1 || a.bare() || b.bare()) {
        out.push(Reason::Name);
    }
    out
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// How a card is named in a "not the same" pair: its UID, so a sync or a
/// restored file keeps the answer.
fn key(e: &Entry) -> String {
    let uid = e.card.uid();
    if uid.is_empty() { e.id.clone() } else { uid }
}

pub fn pair(a: &Entry, b: &Entry) -> (String, String) {
    let (a, b) = (key(a), key(b));
    if a <= b { (a, b) } else { (b, a) }
}

/// Every set of cards that look like one person; a card is in one at most.
/// Group cards and read-only ones take no part.
pub fn find(ix: &Index, not_same: &HashSet<(String, String)>) -> Vec<Suggestion> {
    let cards: Vec<Keys> = ix.people().filter(|e| e.writable).map(Keys::new).collect();

    // Only cards sharing an address, a number's end or the name are compared.
    let mut buckets: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, k) in cards.iter().enumerate() {
        let mut keys: Vec<String> = k.emails.iter().map(|e| format!("e:{e}")).collect();
        for n in &k.numbers {
            let (Number::International(d) | Number::National(d)) = n;
            keys.push(format!("p:{}", &d[d.len() - 6..]));
        }
        if !k.words.is_empty() {
            keys.push(format!("n:{:?}", k.words));
        }
        for key in keys {
            buckets.entry(key).or_default().push(i);
        }
    }

    let mut parent: Vec<usize> = (0..cards.len()).collect();
    let mut links: Vec<(usize, Vec<Reason>)> = Vec::new();
    for b in buckets.values() {
        for (n, &i) in b.iter().enumerate() {
            for &j in &b[n + 1..] {
                let r = reasons(&cards[i], &cards[j]);
                let dismissed = not_same.contains(&pair(cards[i].entry, cards[j].entry));
                if i != j && !r.is_empty() && !dismissed {
                    let (x, y) = (root(&mut parent, i), root(&mut parent, j));
                    parent[x.max(y)] = x.min(y);
                    links.push((i, r));
                }
            }
        }
    }

    let mut why: BTreeMap<usize, BTreeSet<Reason>> = BTreeMap::new();
    for (i, r) in links {
        why.entry(root(&mut parent, i)).or_default().extend(r);
    }
    why.into_iter()
        .map(|(top, reasons)| Suggestion {
            ids: (0..cards.len())
                .filter(|&i| root(&mut parent, i) == top)
                .map(|i| cards[i].entry.id.clone())
                .collect(),
            reasons: reasons.into_iter().collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
