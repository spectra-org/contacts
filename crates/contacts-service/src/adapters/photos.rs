//! The photos' thumbnails: `<state>/contacts/photos/<key>.jpg`, a square
//! of `SIZE` pixels cut from the middle, made once per photo and removed
//! when no card has it any more. Private to the user, like the store.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use image::ImageReader;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;

/// The thumbnail's side in pixels (the detail's 72 px avatar at 2x scale is
/// close; the list's 32 px is far below).
pub const SIZE: u32 = 160;
/// Photos larger than this (bytes) are not decoded.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

pub struct Photos {
    dir: PathBuf,
}

/// `bytes` as a JPEG thumbnail; `None` when it is no image this app reads.
pub fn thumbnail(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut r = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    r.limits(limits);
    let img = r.decode().ok()?;
    let small = img
        .resize_to_fill(SIZE, SIZE, FilterType::Triangle)
        .to_rgb8();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&small)
        .ok()?;
    Some(out)
}

impl Photos {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.jpg"))
    }

    /// The thumbnail's path if it is there.
    pub fn have(&self, key: &str) -> Option<PathBuf> {
        let p = self.path(key);
        p.is_file().then_some(p)
    }

    /// Makes the thumbnail of `bytes`; its path, or `None` when it is no image.
    pub fn put(&self, key: &str, bytes: &[u8]) -> Option<PathBuf> {
        let t = thumbnail(bytes)?;
        if std::fs::create_dir_all(&self.dir).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(0o700));
            }
        }
        let p = self.path(key);
        let tmp = self.dir.join(format!(".{key}.tmp"));
        std::fs::write(&tmp, t).ok()?;
        std::fs::rename(&tmp, &p).ok()?;
        Some(p)
    }

    /// Removes the thumbnails whose key is not in `keep`.
    pub fn retain(&self, keep: &HashSet<String>) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for f in rd.flatten() {
            let p = f.path();
            let stem = stem(&p);
            if p.extension().is_some_and(|e| e == "jpg") && !keep.contains(stem) {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

fn stem(p: &Path) -> &str {
    p.file_stem().and_then(|s| s.to_str()).unwrap_or("")
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small PNG (`w` × `h`, one colour) for fixtures.
    pub fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([200, 120, 40]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_square_thumbnail_kept_and_dropped() {
        let t = tempfile::tempdir().unwrap();
        let ph = Photos::new(t.path().join("photos"));
        assert!(ph.have("a").is_none());
        let p = ph.put("a", &png(400, 300)).unwrap();
        let img = image::open(&p).unwrap();
        assert_eq!((img.width(), img.height()), (SIZE, SIZE));
        assert!(ph.put("b", b"not an image").is_none());
        ph.put("c", &png(20, 20)).unwrap();
        ph.retain(&HashSet::from(["c".to_string()]));
        assert!(ph.have("a").is_none() && ph.have("c").is_some());
        assert!(
            thumbnail(b"P3\n2 1\n255\n255 0 0 0 0 255\n").is_some(),
            "plain pnm"
        );
    }
}
