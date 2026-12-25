//! A card's PHOTO: inline (vCard 4's `data:` URI, vCard 3's `ENCODING=b`)
//! or a link (`VALUE=uri`, an `http(s)` address). Which links are fetched
//! is the sync's rule; here only what the card says.

use base64::Engine;

use super::vcard::{Card, Prop};

/// Inline photos larger than this (base64 text) are left out.
pub const MAX_INLINE: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Photo {
    /// The image's bytes.
    Data(Vec<u8>),
    /// Where it is.
    Uri(String),
}

fn prop(c: &Card) -> Option<&Prop> {
    let mut all = c.all("PHOTO").filter(|p| !p.value.trim().is_empty());
    let first = all.next()?;
    Some(
        std::iter::once(first)
            .chain(all)
            .find(|p| p.param("PREF").contains(&"1") || has_pref_type(p))
            .unwrap_or(first),
    )
}

fn has_pref_type(p: &Prop) -> bool {
    p.param("TYPE")
        .iter()
        .any(|t| t.eq_ignore_ascii_case("pref"))
}

/// A short stable name for the card's photo (FNV-1a of its value), the
/// thumbnail's file name; `None` without a photo. A link's key also holds
/// the card's `etag`: the file at the same address may change, and the
/// card's version moves with it (Nextcloud keeps the photo in the card),
/// so a new version is fetched again; an inline photo needs no such hint.
pub fn key(c: &Card, etag: Option<&str>) -> Option<String> {
    let p = prop(c)?;
    let link = matches!(photo_of(p), Some(Photo::Uri(_)));
    let version = etag.filter(|_| link).unwrap_or("");
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in p.value.trim().bytes().chain(version.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    Some(format!("{h:016x}"))
}

fn decode(s: &str) -> Option<Vec<u8>> {
    if s.len() > MAX_INLINE {
        return None;
    }
    let s: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\\')
        .collect();
    let e = &base64::engine::general_purpose::STANDARD;
    e.decode(&s)
        .or_else(|_| {
            base64::engine::general_purpose::STANDARD_NO_PAD.decode(s.trim_end_matches('='))
        })
        .ok()
        .filter(|b| !b.is_empty())
}

/// Replaces every photo of the card with this JPEG (`None`: removes them),
/// written as the card's version does it.
pub fn set(c: &mut Card, jpeg: Option<&[u8]>) {
    c.remove("PHOTO");
    let Some(bytes) = jpeg else { return };
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    let p = if c.version().starts_with('4') {
        Prop::new("PHOTO", format!("data:image/jpeg;base64,{data}"))
    } else {
        let mut p = Prop::new("PHOTO", data);
        p.params.push(("ENCODING".into(), vec!["b".into()]));
        p.params.push(("TYPE".into(), vec!["JPEG".into()]));
        p
    };
    c.props.push(p);
}

/// The card's photo, if it has one this app can read.
pub fn photo(c: &Card) -> Option<Photo> {
    photo_of(prop(c)?)
}

fn photo_of(p: &Prop) -> Option<Photo> {
    let v = p.value.trim();
    let enc = p.param("ENCODING");
    if enc
        .iter()
        .any(|e| e.eq_ignore_ascii_case("b") || e.eq_ignore_ascii_case("base64"))
    {
        return decode(v).map(Photo::Data);
    }
    if v.len() > 5 && v[..5].eq_ignore_ascii_case("data:") {
        // `data:image/jpeg;base64,…` (a writer may escape `;` and `,`).
        let v = v.replace("\\,", ",").replace("\\;", ";");
        let (head, data) = v.split_once(',')?;
        return head
            .to_ascii_lowercase()
            .ends_with(";base64")
            .then(|| decode(data))
            .flatten()
            .map(Photo::Data);
    }
    let lower = v.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Some(Photo::Uri(p.text()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(line: &str) -> Card {
        Card::parse(&format!(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:u\r\nFN:U\r\n{line}\r\nEND:VCARD\r\n"
        ))
        .unwrap()
    }

    #[test]
    fn inline_in_every_form() {
        let want = Some(Photo::Data(b"hello photo".to_vec()));
        for l in [
            "PHOTO;ENCODING=b;TYPE=JPEG:aGVsbG8gcGhvdG8=",
            "PHOTO;ENCODING=BASE64;TYPE=image/png:aGVsbG8g\r\n cGhvdG8=",
            "PHOTO:data:image/jpeg;base64,aGVsbG8gcGhvdG8=",
            "PHOTO:data:image/jpeg\\;base64\\,aGVsbG8gcGhvdG8",
            "PHOTO;VALUE=URI:DATA:image/png;BASE64,aGVsbG8gcGhvdG8=",
        ] {
            assert_eq!(photo(&card(l)), want, "{l}");
        }
    }

    #[test]
    fn links_and_nothing() {
        assert_eq!(
            photo(&card(
                "PHOTO;VALUE=uri:https://dav.example.invalid/p/ana.jpg"
            )),
            Some(Photo::Uri("https://dav.example.invalid/p/ana.jpg".into()))
        );
        for l in [
            "NOTE:no photo",
            "PHOTO:",
            "PHOTO:data:image/png,plain",
            "PHOTO;ENCODING=b:!!!",
            "PHOTO:file:///etc/passwd",
        ] {
            assert_eq!(photo(&card(l)), None, "{l}");
        }
    }

    #[test]
    fn the_key_follows_the_photo() {
        let a = key(&card("PHOTO;ENCODING=b:aGVsbG8="), None).unwrap();
        assert_eq!(a.len(), 16);
        assert_eq!(
            key(&card("PHOTO;ENCODING=b:aGVsbG8="), Some("\"e2\"")),
            Some(a.clone()),
            "an inline photo ignores the card's version"
        );
        assert_ne!(key(&card("PHOTO;ENCODING=b:aGVsbG9="), None), Some(a));
        assert_eq!(key(&card("NOTE:x"), None), None);
    }

    #[test]
    fn a_links_key_follows_the_cards_version() {
        let c = card("PHOTO;VALUE=uri:https://dav.example.invalid/p/ana.jpg");
        let e1 = key(&c, Some("\"e1\"")).unwrap();
        assert_eq!(key(&c, Some("\"e1\"")), Some(e1.clone()));
        assert_ne!(key(&c, Some("\"e2\"")), Some(e1.clone()));
        assert_ne!(key(&c, None), Some(e1));
    }

    #[test]
    fn set_in_the_cards_version() {
        for (v, head) in [
            ("3.0", "PHOTO;ENCODING=b;TYPE=JPEG:aGVsbG8="),
            ("4.0", "PHOTO:data:image/jpeg;base64,aGVsbG8="),
        ] {
            let mut c = Card::parse(&format!(
                "BEGIN:VCARD\r\nVERSION:{v}\r\nUID:u\r\nPHOTO;VALUE=uri:https://x.example/a.jpg\r\nPHOTO:https://x.example/b.jpg\r\nX-KEEP:1\r\nEND:VCARD\r\n"
            ))
            .unwrap();
            set(&mut c, Some(b"hello"));
            assert_eq!(c.all("PHOTO").count(), 1, "replaced");
            assert!(c.write().contains(head), "{}", c.write());
            assert_eq!(photo(&c), Some(Photo::Data(b"hello".to_vec())));
            assert_eq!(c.version(), v);
            assert!(c.first("X-KEEP").is_some());
            set(&mut c, None);
            assert!(c.first("PHOTO").is_none());
        }
    }

    #[test]
    fn the_preferred_photo_first() {
        let c = card("PHOTO:https://x.example/a.jpg\r\nPHOTO;PREF=1:https://x.example/b.jpg");
        assert_eq!(
            photo(&c),
            Some(Photo::Uri("https://x.example/b.jpg".into()))
        );
    }
}
