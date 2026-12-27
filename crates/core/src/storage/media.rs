//! Image variants: decode, check, shrink, re-encode, metadata dropped.
//!
//! **Ruling (#90, revised in the files polish): the variant format follows
//! the source.** The only pure-Rust WebP encoder (`image-webp`) is lossless,
//! which suits screenshots, logos and drawings (PNG, GIF, WebP sources) but
//! makes photos larger than the JPEG they came from. So PNG, GIF and WebP
//! sources get lossless WebP variants and JPEG sources (photos) get JPEG
//! variants at quality [`JPEG_QUALITY`]. AVIF and lossy WebP wait for a
//! pure-Rust encoder that is fast on a mini PC; the variant table carries a
//! content type per row, so the switch needs no migration. One exception: a
//! source that is already a plain lossy WebP became several times larger when
//! re-encoded without loss, so its own bytes are the `full` variant; narrower
//! ones are made as JPEG, and only where they weigh less than it does.
//!
//! **Ruling: the original is kept, never served as site media.** The owner's
//! download and share links give back the exact bytes they uploaded (a file
//! transfer must not alter files); the public site and the dashboard's
//! previews only ever get variants, which carry no metadata (EXIF GPS
//! included) and are at most [`MAX_EDGE`] pixels on the long edge. A plain
//! lossy WebP's `full` variant is byte for byte the upload: that form holds
//! one frame and has no place for metadata.
//!
//! **Memory (the site runs under `MemoryMax=96M`):** sources over
//! [`MAX_SOURCE_BYTES`] or [`MAX_PIXELS`] are refused before decoding (no
//! decompression bombs), the source bytes are dropped once decoded, sizes
//! are made with the area-averaging `thumbnail` resampler (no full-size
//! float buffer, unlike `resize`), and one image is processed at a time
//! across the process ([`GATE`]).

use super::content::IMAGE_TYPES;
use image::{
    DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageFormat, ImageReader,
};
use std::io::Cursor;
use std::sync::Mutex;

/// Widths a page may ask for; none is larger than the original.
pub const WIDTHS: &[u32] = &[320, 640, 1280, 1920];

/// The longest edge any variant has: larger originals are scaled down.
pub const MAX_EDGE: u32 = 2560;

/// 16 megapixels: larger images are refused before they are decoded
/// (16 MP is 48 MB as RGB, the most one decode may take under the limit).
pub const MAX_PIXELS: u64 = 16_000_000;

/// The largest original the helpers read into memory.
pub const MAX_SOURCE_BYTES: u64 = 20 * 1024 * 1024;

/// JPEG variants' quality.
pub const JPEG_QUALITY: u8 = 82;

/// One image decoded at a time in the whole process (memory budget).
static GATE: Mutex<()> = Mutex::new(());

fn gate() -> std::sync::MutexGuard<'static, ()> {
    GATE.lock().unwrap_or_else(|p| p.into_inner())
}

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("not a supported image type")]
    Unsupported,
    #[error("the bytes are not the declared image type")]
    Mismatch,
    #[error("image too large")]
    TooLarge,
    #[error("image could not be decoded")]
    Corrupt,
}

/// One derived image.
#[derive(Debug, Clone)]
pub struct Variant {
    /// `w640.webp` / `w640.jpg`; the largest one is `full.webp` / `full.jpg`.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

fn format_of(content_type: &str) -> Option<ImageFormat> {
    match content_type {
        "image/jpeg" => Some(ImageFormat::Jpeg),
        "image/png" => Some(ImageFormat::Png),
        "image/webp" => Some(ImageFormat::WebP),
        "image/gif" => Some(ImageFormat::Gif),
        _ => None,
    }
}

/// Decodes `bytes`, which must be `content_type`, with orientation applied.
pub fn decode(bytes: &[u8], content_type: &str) -> Result<DynamicImage, MediaError> {
    if !IMAGE_TYPES.contains(&content_type) {
        return Err(MediaError::Unsupported);
    }
    let declared = format_of(content_type).ok_or(MediaError::Unsupported)?;
    let sniffed = image::guess_format(bytes).map_err(|_| MediaError::Mismatch)?;
    if sniffed != declared {
        return Err(MediaError::Mismatch);
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), declared);
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_PIXELS * 4 + 8 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| MediaError::Corrupt)?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(MediaError::TooLarge);
    }
    let orientation = decoder.orientation().ok();
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| match e {
        image::ImageError::Limits(_) => MediaError::TooLarge,
        _ => MediaError::Corrupt,
    })?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    Ok(img)
}

/// 8-bit RGB or RGBA, converted only when the image is in another layout.
fn with_8bit<T>(img: &DynamicImage, f: impl FnOnce(&[u8], u32, u32, ExtendedColorType) -> T) -> T {
    let (w, h) = (img.width(), img.height());
    match img {
        DynamicImage::ImageRgb8(b) => f(b.as_raw(), w, h, ExtendedColorType::Rgb8),
        DynamicImage::ImageRgba8(b) => f(b.as_raw(), w, h, ExtendedColorType::Rgba8),
        other if other.color().has_alpha() => {
            f(other.to_rgba8().as_raw(), w, h, ExtendedColorType::Rgba8)
        }
        other => f(other.to_rgb8().as_raw(), w, h, ExtendedColorType::Rgb8),
    }
}

fn encode_webp(img: &DynamicImage) -> Result<Vec<u8>, MediaError> {
    let mut out = Vec::new();
    with_8bit(img, |buf, w, h, t| {
        image::codecs::webp::WebPEncoder::new_lossless(&mut out).write_image(buf, w, h, t)
    })
    .map_err(|_| MediaError::Corrupt)?;
    Ok(out)
}

fn encode_jpeg(img: &DynamicImage, quality: u8) -> Result<Vec<u8>, MediaError> {
    let mut out = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    match img {
        DynamicImage::ImageRgb8(b) => enc.write_image(
            b.as_raw(),
            img.width(),
            img.height(),
            ExtendedColorType::Rgb8,
        ),
        other => {
            let rgb = other.to_rgb8();
            enc.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )
        }
    }
    .map_err(|_| MediaError::Corrupt)?;
    Ok(out)
}

/// Re-encodes an image in its own format with every metadata block
/// dropped (EXIF, GPS, XMP, ICC text), orientation applied first. For small
/// sensitive uploads that must not keep where or with what they were taken.
/// JPEG is re-encoded at quality 90; PNG, GIF and WebP losslessly.
pub fn strip_metadata(bytes: &[u8], content_type: &str) -> Result<Vec<u8>, MediaError> {
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err(MediaError::TooLarge);
    }
    let _one = gate();
    let img = decode(bytes, content_type)?;
    let mut out = Vec::new();
    match content_type {
        "image/jpeg" => out = encode_jpeg(&img, 90)?,
        "image/webp" => out = encode_webp(&img)?,
        "image/png" => img
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .map_err(|_| MediaError::Corrupt)?,
        "image/gif" => DynamicImage::ImageRgba8(img.to_rgba8())
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Gif)
            .map_err(|_| MediaError::Corrupt)?,
        _ => return Err(MediaError::Unsupported),
    }
    Ok(out)
}

/// One re-encoded copy at most `edge` pixels on the long edge, metadata
/// dropped: JPEG for a JPEG source, WebP for the others.
pub fn shrink(
    bytes: Vec<u8>,
    content_type: &str,
    edge: u32,
) -> Result<(&'static str, Vec<u8>), MediaError> {
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err(MediaError::TooLarge);
    }
    let _one = gate();
    let mut img = decode(&bytes, content_type)?;
    drop(bytes);
    let (w, h) = fit(img.width(), img.height(), edge);
    if (w, h) != (img.width(), img.height()) {
        img = img.thumbnail_exact(w, h);
    }
    Ok(if content_type == "image/jpeg" {
        ("image/jpeg", encode_jpeg(&img, JPEG_QUALITY)?)
    } else {
        ("image/webp", encode_webp(&img)?)
    })
}

/// `(w, h)` scaled so neither edge exceeds `edge`, aspect kept.
fn fit(w: u32, h: u32, edge: u32) -> (u32, u32) {
    if w <= edge && h <= edge {
        return (w, h);
    }
    if w >= h {
        (
            edge,
            ((u64::from(h) * u64::from(edge)) / u64::from(w)).max(1) as u32,
        )
    } else {
        (
            ((u64::from(w) * u64::from(edge)) / u64::from(h)).max(1) as u32,
            edge,
        )
    }
}

/// Whether `bytes` is a WebP of one lossy frame and nothing else. That form
/// has no alpha channel and no place for metadata (both need the extended
/// form), so its bytes can be served as they are. EXIF, XMP and ICC chunks,
/// and so a photo's place, need the extended (`VP8X`) form or a second
/// chunk; this refuses both, and every such file is re-encoded as before,
/// which drops them.
fn is_plain_lossy_webp(bytes: &[u8]) -> bool {
    let le = |at: usize| {
        let four: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
        Some(u64::from(u32::from_le_bytes(four)))
    };
    bytes.get(..4) == Some(b"RIFF".as_slice())
        && bytes.get(8..16) == Some(b"WEBPVP8 ".as_slice())
        && le(4) == Some((bytes.len() as u64).saturating_sub(8))
        // The frame is the last thing in the file (padded to an even length).
        && le(16).map(|n| n + (n & 1) + 20) == Some(bytes.len() as u64)
}

/// The variants for one original: each width in [`WIDTHS`] narrower than
/// the (capped) original, plus `full` at the original size up to
/// [`MAX_EDGE`]. WebP for PNG, GIF and WebP sources; JPEG for JPEG ones. A
/// plain lossy WebP keeps its bytes as `full` and gets the JPEG narrower ones
/// that weigh less than those bytes.
/// Takes the bytes by value so they are freed as soon as they are decoded.
pub fn variants(bytes: Vec<u8>, content_type: &str) -> Result<Vec<Variant>, MediaError> {
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err(MediaError::TooLarge);
    }
    let _one = gate();
    let img = decode(&bytes, content_type)?;
    let lossy_webp = content_type == "image/webp" && is_plain_lossy_webp(&bytes);
    // Kept only when it can be served as it is; otherwise freed here.
    let small_enough = img.width().max(img.height()) <= MAX_EDGE;
    let as_is = (lossy_webp && small_enough).then_some(bytes);
    let (fw, fh) = fit(img.width(), img.height(), MAX_EDGE);
    let base = if (fw, fh) == (img.width(), img.height()) {
        img
    } else {
        img.thumbnail_exact(fw, fh)
    };
    let jpeg = content_type == "image/jpeg" || lossy_webp;
    let (ext, ct) = if jpeg {
        ("jpg", "image/jpeg")
    } else {
        ("webp", "image/webp")
    };
    let encode = |i: &DynamicImage| {
        if jpeg {
            encode_jpeg(i, JPEG_QUALITY)
        } else {
            encode_webp(i)
        }
    };
    let mut out = Vec::new();
    for &w in WIDTHS.iter().filter(|&&w| w < base.width()) {
        let h = ((u64::from(base.height()) * u64::from(w)) / u64::from(base.width())).max(1) as u32;
        let small = base.thumbnail_exact(w, h);
        let bytes = encode(&small)?;
        // A narrower copy that weighs as much as the kept upload saves a
        // visitor nothing: leave it out, and `pick` serves a wider one.
        if as_is.as_ref().is_some_and(|full| bytes.len() >= full.len()) {
            continue;
        }
        out.push(Variant {
            name: format!("w{w}.{ext}"),
            width: w,
            height: h,
            content_type: ct,
            bytes,
        });
    }
    let (name, content_type, bytes) = match as_is {
        Some(original) => ("full.webp".to_owned(), "image/webp", original),
        None => (format!("full.{ext}"), ct, encode(&base)?),
    };
    out.push(Variant {
        name,
        width: base.width(),
        height: base.height(),
        content_type,
        bytes,
    });
    Ok(out)
}

/// The variant to serve for a requested width: the smallest one at least
/// that wide, else the largest.
pub fn pick(names: &[(String, u32)], want: u32) -> Option<&str> {
    let mut sorted: Vec<&(String, u32)> = names.iter().collect();
    sorted.sort_by_key(|(_, w)| *w);
    sorted
        .iter()
        .find(|(_, w)| *w >= want)
        .or_else(|| sorted.last())
        .map(|(n, _)| n.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])
        });
        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn variants_are_webp_and_never_upscaled() {
        let v = variants(png(700, 350), "image/png").unwrap();
        let names: Vec<_> = v
            .iter()
            .map(|v| (v.name.as_str(), v.width, v.height))
            .collect();
        assert_eq!(
            names,
            vec![
                ("w320.webp", 320, 160),
                ("w640.webp", 640, 320),
                ("full.webp", 700, 350)
            ]
        );
        for x in &v {
            assert_eq!(image::guess_format(&x.bytes).unwrap(), ImageFormat::WebP);
        }
    }

    /// A 400 by 200 flat colour, saved by `cwebp -q 75`.
    const LOSSY_WEBP: &[u8] = b"RIFF\x0e\x01\x00\x00WEBPVP8 \x02\x01\x00\x000\x15\x00\x9d\x01*\x90\x01\xc8\x00>\x91H\xa1M%\xa4#\x22 (\x00\xb0\x12\x09in\xe1wa\x10\x9c\x00\x00\x16\x96\xc9\xc8{\xed\x93\x90\xf7\xdb'!\xef\xb6NC\xdfl\x9c\x87\xbe\xd99\x1f\xf3\xc9\xc8{\xed\x93\x90\xf7\xdb'8\x88\xb99\x0f}\xb2r\x1e\xfbe\x03/\x17'!\xef\xb6NC\xdfl\xc6Z{d\xe4=\xf6\xc9\xc8{\xed\xcc\xbfOl\x9c\x87\xbe\xd99\x0f~\x00\x80{\xed\x93\x90\xf7\xdb'!\xf0\x1f\xa5\xda\xf1rr\x1e\xfbd\xe4>\x85\xf4\xbb^.NC\xdfl\x9c\x88\x81\xe4\xe4=\xf6\xc9\xc8{\xed\x93\x91\xff<\x9c\x87\xbe\xd99\x0f}\xb2s\x88\x8b\x93\x90\xf7\xdb'!\xef\xac\x00\x00\xfe\xff\xb2\xdd\xff\xff\xea\x0c\xff\xc83\xff \xcf\xd5K\xff\x0d\xaa\xb2\xa4\x88Y{\xb9{\xb9{\xb9{\xb9{\xb9{\xb9{\xb9{\xb9{\xb9{\xb9{\xb7\xfd\x1e\x00\xb0\xbc\x88[\xc8\x85\xbc\x88[\xc8\x85\xbc\x88[\xc8\x85\xbc\x88[\xc8\x85\xbc\x88[\xc8\x85\xbc\x80\x00\x00\x00";

    #[test]
    fn a_plain_lossy_webp_is_served_as_it_is() {
        let v = variants(LOSSY_WEBP.to_vec(), "image/webp").unwrap();
        let got: Vec<_> = v
            .iter()
            .map(|v| (v.name.as_str(), v.width, v.content_type))
            .collect();
        // No `w320.jpg`: it would weigh more than the whole upload.
        assert_eq!(got, [("full.webp", 400, "image/webp")]);
        assert_eq!(v[0].bytes, LOSSY_WEBP);
        // With anything after the frame it is re-encoded like any other.
        let mut longer = LOSSY_WEBP.to_vec();
        longer.extend_from_slice(b"more");
        assert!(!is_plain_lossy_webp(&longer));
        assert!(!is_plain_lossy_webp(&png(4, 4)));
    }

    /// `LOSSY_WEBP` made heavy: zeros at the end of its frame, which the
    /// decoder reads past, with both sizes counting them.
    fn heavy_lossy_webp() -> Vec<u8> {
        let mut file = LOSSY_WEBP.to_vec();
        file.resize(file.len() + 30_000, 0);
        let riff = (file.len() - 8) as u32;
        let frame = (file.len() - 20) as u32;
        file[4..8].copy_from_slice(&riff.to_le_bytes());
        file[16..20].copy_from_slice(&frame.to_le_bytes());
        file
    }

    #[test]
    fn a_narrower_jpeg_is_made_only_where_it_weighs_less_than_the_upload() {
        let source = heavy_lossy_webp();
        assert!(is_plain_lossy_webp(&source));
        let v = variants(source.clone(), "image/webp").unwrap();
        let got: Vec<_> = v.iter().map(|v| (v.name.as_str(), v.width)).collect();
        assert_eq!(got, [("w320.jpg", 320), ("full.webp", 400)]);
        assert!(v[0].bytes.len() < source.len());
        assert_eq!(v[1].bytes, source);
    }

    /// `LOSSY_WEBP`'s frame with an EXIF chunk after it, in the extended
    /// form (`extended`) or wrongly without its header.
    fn lossy_webp_with_exif(extended: bool) -> Vec<u8> {
        let chunk = |name: &[u8; 4], data: &[u8]| {
            let mut c = name.to_vec();
            c.extend((data.len() as u32).to_le_bytes());
            c.extend(data);
            c.resize(c.len() + data.len() % 2, 0);
            c
        };
        let mut body = b"WEBP".to_vec();
        if extended {
            // Flags (EXIF), three reserved bytes, width - 1, height - 1.
            body.extend(chunk(b"VP8X", &[8, 0, 0, 0, 0x8f, 1, 0, 0xc7, 0, 0]));
        }
        body.extend(&LOSSY_WEBP[12..]);
        body.extend(chunk(b"EXIF", b"a-place-that-must-not-leave"));
        let mut file = b"RIFF".to_vec();
        file.extend((body.len() as u32).to_le_bytes());
        file.extend(body);
        file
    }

    #[test]
    fn a_webp_that_carries_exif_is_re_encoded_without_it() {
        let holds = |bytes: &[u8], what: &[u8]| bytes.windows(what.len()).any(|w| w == what);
        for extended in [true, false] {
            let source = lossy_webp_with_exif(extended);
            assert!(holds(&source, b"a-place-that-must-not-leave"));
            assert!(!is_plain_lossy_webp(&source), "extended {extended}");
        }
        let v = variants(lossy_webp_with_exif(true), "image/webp").unwrap();
        for x in &v {
            assert_eq!(x.content_type, "image/webp");
            assert!(!holds(&x.bytes, b"EXIF"), "{}", x.name);
            assert!(
                !holds(&x.bytes, b"a-place-that-must-not-leave"),
                "{}",
                x.name
            );
        }
    }

    #[test]
    fn declared_type_must_match_the_bytes() {
        assert!(matches!(
            variants(png(10, 10), "image/jpeg"),
            Err(MediaError::Mismatch)
        ));
        assert!(matches!(
            variants(b"<svg onload=alert(1)>".to_vec(), "image/png"),
            Err(MediaError::Mismatch)
        ));
        assert!(matches!(
            variants(b"<html>".to_vec(), "text/html"),
            Err(MediaError::Unsupported)
        ));
        let mut cut = png(50, 50);
        cut.truncate(60);
        assert!(variants(cut, "image/png").is_err());
    }

    #[test]
    fn a_decompression_bomb_is_refused_before_decoding() {
        // A valid PNG header claiming 50000 × 50000 pixels.
        let mut bomb = png(1, 1);
        bomb[16..20].copy_from_slice(&50_000u32.to_be_bytes());
        bomb[20..24].copy_from_slice(&50_000u32.to_be_bytes());
        assert!(matches!(
            variants(bomb, "image/png"),
            Err(MediaError::TooLarge | MediaError::Corrupt)
        ));
    }

    #[test]
    fn stripping_drops_exif_and_keeps_the_format() {
        // A JPEG carrying an EXIF APP1 block with a marker string.
        let img =
            DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([200, 10, 10])));
        let mut jpeg = Vec::new();
        img.write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
            .unwrap();
        let mut exif = b"Exif\0\0MM\0*\0\0\0\x08\0\0GPS-SECRET-LOCATION".to_vec();
        let len = (exif.len() + 2) as u16;
        let mut app1 = vec![0xFF, 0xE1];
        app1.extend_from_slice(&len.to_be_bytes());
        app1.append(&mut exif);
        let mut tagged = jpeg[..2].to_vec();
        tagged.extend_from_slice(&app1);
        tagged.extend_from_slice(&jpeg[2..]);
        assert!(tagged.windows(10).any(|w| w == b"GPS-SECRET"));
        let clean = strip_metadata(&tagged, "image/jpeg").unwrap();
        assert!(!clean.windows(10).any(|w| w == b"GPS-SECRET"));
        assert_eq!(image::guess_format(&clean).unwrap(), ImageFormat::Jpeg);
        let p = strip_metadata(&png(4, 4), "image/png").unwrap();
        assert_eq!(image::guess_format(&p).unwrap(), ImageFormat::Png);
        assert!(strip_metadata(b"%PDF-1.4", "application/pdf").is_err());
    }

    fn tagged_jpeg(w: u32, h: u32) -> Vec<u8> {
        let img =
            DynamicImage::ImageRgb8(image::RgbImage::from_pixel(w, h, image::Rgb([20, 90, 160])));
        let mut jpeg = Vec::new();
        img.write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
            .unwrap();
        let mut exif = b"Exif\0\0MM\0*\0\0\0\x08\0\0GPS-SECRET-LOCATION".to_vec();
        let len = (exif.len() + 2) as u16;
        let mut tagged = jpeg[..2].to_vec();
        tagged.extend_from_slice(&[0xFF, 0xE1]);
        tagged.extend_from_slice(&len.to_be_bytes());
        tagged.append(&mut exif);
        tagged.extend_from_slice(&jpeg[2..]);
        tagged
    }

    #[test]
    fn photos_get_jpeg_variants_without_metadata() {
        let src = tagged_jpeg(700, 400);
        assert!(src.windows(10).any(|w| w == b"GPS-SECRET"));
        let v = variants(src, "image/jpeg").unwrap();
        let names: Vec<_> = v
            .iter()
            .map(|v| (v.name.as_str(), v.content_type))
            .collect();
        assert_eq!(
            names,
            vec![
                ("w320.jpg", "image/jpeg"),
                ("w640.jpg", "image/jpeg"),
                ("full.jpg", "image/jpeg")
            ]
        );
        for x in &v {
            assert_eq!(image::guess_format(&x.bytes).unwrap(), ImageFormat::Jpeg);
            assert!(!x.bytes.windows(10).any(|w| w == b"GPS-SECRET"));
        }
    }

    #[test]
    fn large_originals_are_capped_at_the_max_edge() {
        let v = variants(png(3000, 1000), "image/png").unwrap();
        let full = v.iter().find(|v| v.name == "full.webp").unwrap();
        assert_eq!((full.width, full.height), (MAX_EDGE, 853));
        assert!(
            v.iter()
                .all(|v| v.width <= MAX_EDGE && v.height <= MAX_EDGE)
        );
        // Portrait: the height is the long edge.
        let v = variants(png(600, 3000), "image/png").unwrap();
        let full = v.iter().find(|v| v.name == "full.webp").unwrap();
        assert_eq!((full.width, full.height), (512, MAX_EDGE));
        assert_eq!(fit(100, 50, MAX_EDGE), (100, 50));
    }

    #[test]
    fn too_many_pixels_are_refused() {
        // 4100 × 4100 is over 16 MP; refused without decoding the pixels.
        let mut big = png(1, 1);
        big[16..20].copy_from_slice(&4100u32.to_be_bytes());
        big[20..24].copy_from_slice(&4100u32.to_be_bytes());
        assert!(matches!(
            variants(big, "image/png"),
            Err(MediaError::TooLarge | MediaError::Corrupt)
        ));
    }

    #[test]
    fn pick_takes_the_smallest_wide_enough() {
        let n = vec![
            ("w320.webp".into(), 320),
            ("full.webp".into(), 700),
            ("w640.webp".into(), 640),
        ];
        assert_eq!(pick(&n, 500), Some("w640.webp"));
        assert_eq!(pick(&n, 100), Some("w320.webp"));
        assert_eq!(pick(&n, 5000), Some("full.webp"));
        assert_eq!(pick(&[], 5), None);
    }
}
