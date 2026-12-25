//! The photos' thumbnails: `<state>/contacts/photos/<key>.jpg`, a square
//! of `SIZE` pixels cut from the middle, made once per photo and removed
//! when no card has it any more. Private to the user, like the store.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader};

/// The thumbnail's side in pixels (the detail's 72 px avatar at 2x scale is
/// close; the list's 32 px is far below).
pub const SIZE: u32 = 160;
/// Photos larger than this (bytes) are not decoded.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
/// A picked picture as it goes to the server: a square of at most this side
/// and this many bytes (servers cap a card's size).
pub const UPLOAD_SIDE: u32 = 512;
pub const UPLOAD_BYTES: usize = 90 * 1024;
/// The largest file read as a picture.
pub const PICKED_BYTES: u64 = 32 * 1024 * 1024;

/// The picture the user picked, made ready for the card (`upload`); `None`
/// when it is no regular file, too large or no image.
pub fn picked(path: &Path) -> Option<Vec<u8>> {
    let m = std::fs::metadata(path).ok()?;
    if !m.is_file() || m.len() > PICKED_BYTES {
        return None;
    }
    upload(&std::fs::read(path).ok()?)
}

pub struct Photos {
    dir: PathBuf,
}

/// `bytes` decoded upright (a camera's EXIF turn applied).
fn decode(bytes: &[u8]) -> Option<DynamicImage> {
    let mut r = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12_000);
    limits.max_image_height = Some(12_000);
    limits.max_alloc = Some(512 * 1024 * 1024);
    r.limits(limits);
    let mut d = r.into_decoder().ok()?;
    let turn = d.orientation().ok();
    let mut img = DynamicImage::from_decoder(d).ok()?;
    if let Some(t) = turn {
        img.apply_orientation(t);
    }
    Some(img)
}

fn jpeg(img: &DynamicImage, quality: u8) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode_image(&img.to_rgb8())
        .ok()?;
    Some(out)
}

/// `bytes` as a JPEG thumbnail; `None` when it is no image this app reads.
pub fn thumbnail(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let small = decode(bytes)?.resize_to_fill(SIZE, SIZE, FilterType::Triangle);
    jpeg(&small, 85)
}

/// A transparent picture on white (JPEG has no alpha).
fn flatten(img: DynamicImage) -> DynamicImage {
    if !img.color().has_alpha() {
        return img;
    }
    let mut rgba = img.to_rgba8();
    for p in rgba.pixels_mut() {
        let a = u32::from(p[3]);
        for c in &mut p.0[..3] {
            *c = ((u32::from(*c) * a + 255 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    rgba.into()
}

/// A picked picture as the card's photo: the middle square, scaled down (never
/// up) and compressed under `UPLOAD_BYTES`; `None` when it is no image.
pub fn upload(bytes: &[u8]) -> Option<Vec<u8>> {
    let img = flatten(decode(bytes)?);
    let full = img.width().min(img.height()).min(UPLOAD_SIDE);
    for side in [full, full * 3 / 4, full / 2] {
        let side = side.max(1);
        let small = img.resize_to_fill(side, side, FilterType::Lanczos3);
        for quality in [85, 75, 65, 50] {
            let out = jpeg(&small, quality)?;
            if out.len() <= UPLOAD_BYTES {
                return Some(out);
            }
        }
    }
    None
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
    fn a_picked_file_becomes_a_small_square_jpeg() {
        // Noise: the worst case for the size.
        let noise = image::RgbImage::from_fn(1600, 1200, |x, y| {
            let n = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(1_103_515_245))
                .wrapping_add(x.wrapping_mul(y))
                .wrapping_mul(2_246_822_519);
            image::Rgb([(n >> 8) as u8, (n >> 16) as u8, (n >> 24) as u8])
        });
        let mut src = std::io::Cursor::new(Vec::new());
        noise.write_to(&mut src, image::ImageFormat::Png).unwrap();
        let out = upload(&src.into_inner()).unwrap();
        assert!(out.len() <= UPLOAD_BYTES, "{}", out.len());
        assert_eq!(image::guess_format(&out).unwrap(), image::ImageFormat::Jpeg);
        let img = image::load_from_memory(&out).unwrap();
        assert!(img.width() == img.height() && img.width() <= UPLOAD_SIDE);

        let small = upload(&png(100, 80)).unwrap();
        let small = image::load_from_memory(&small).unwrap();
        assert_eq!(small.width(), 80, "never upscaled");
        assert!(upload(b"not an image").is_none());
    }

    #[test]
    fn transparency_turns_white() {
        let img = image::RgbaImage::from_pixel(10, 10, image::Rgba([0, 0, 0, 0]));
        let mut src = std::io::Cursor::new(Vec::new());
        img.write_to(&mut src, image::ImageFormat::Png).unwrap();
        let out = upload(&src.into_inner()).unwrap();
        let out = image::load_from_memory(&out).unwrap().to_rgb8();
        assert!(out.get_pixel(5, 5).0.iter().all(|c| *c > 245));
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
