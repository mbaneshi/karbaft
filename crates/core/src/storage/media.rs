//! Image variants for site media: decode, check, resize, re-encode.
//!
//! **Ruling (#90): WebP only, lossless.** The only pure-Rust AVIF encoder
//! (`ravif` on `rav1e`) adds a heavy build and minutes of CPU per large
//! image on a mini PC; `image-webp` is small and pure Rust but encodes
//! lossless only. AVIF (and lossy WebP) wait for a consumer that needs the
//! bytes saved; the variant table already carries a content type per row.
//!
//! Re-encoding drops every metadata block (EXIF GPS included) after the
//! EXIF orientation has been applied, so a phone photo published on a site
//! leaks no location. Decoding is bounded ([`MAX_PIXELS`]) against
//! decompression bombs, and the bytes must decode as the type declared.

use super::content::IMAGE_TYPES;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use std::io::Cursor;

/// Widths a public page may ask for; none is larger than the original.
pub const WIDTHS: &[u32] = &[320, 640, 1280, 1920];

/// 40 megapixels: larger images are refused before they are decoded.
pub const MAX_PIXELS: u64 = 40_000_000;

/// The largest original the helpers read into memory.
pub const MAX_SOURCE_BYTES: u64 = 30 * 1024 * 1024;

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
    /// `w640.webp`; the original-size one is `full.webp`.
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
    limits.max_alloc = Some(MAX_PIXELS * 4 + 64 * 1024 * 1024);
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

fn encode_webp(img: &DynamicImage) -> Result<Vec<u8>, MediaError> {
    // Lossless WebP takes 8-bit RGB(A).
    let img = if img.color().has_alpha() {
        DynamicImage::ImageRgba8(img.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(img.to_rgb8())
    };
    let mut out = Vec::new();
    img.write_with_encoder(image::codecs::webp::WebPEncoder::new_lossless(&mut out))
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
    let img = decode(bytes, content_type)?;
    let mut out = Vec::new();
    match content_type {
        "image/jpeg" => {
            let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
            rgb.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut out, 90,
            ))
            .map_err(|_| MediaError::Corrupt)?;
        }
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

/// The variants for one original: each width in [`WIDTHS`] narrower than
/// the original, plus `full.webp` at the original size.
pub fn variants(bytes: &[u8], content_type: &str) -> Result<Vec<Variant>, MediaError> {
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err(MediaError::TooLarge);
    }
    let img = decode(bytes, content_type)?;
    let mut out = Vec::new();
    for &w in WIDTHS.iter().filter(|&&w| w < img.width()) {
        let h = ((u64::from(img.height()) * u64::from(w)) / u64::from(img.width())).max(1) as u32;
        let resized = img.resize_exact(w, h, FilterType::Lanczos3);
        out.push(Variant {
            name: format!("w{w}.webp"),
            width: w,
            height: h,
            content_type: "image/webp",
            bytes: encode_webp(&resized)?,
        });
    }
    out.push(Variant {
        name: "full.webp".into(),
        width: img.width(),
        height: img.height(),
        content_type: "image/webp",
        bytes: encode_webp(&img)?,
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
        let v = variants(&png(700, 350), "image/png").unwrap();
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

    #[test]
    fn declared_type_must_match_the_bytes() {
        assert!(matches!(
            variants(&png(10, 10), "image/jpeg"),
            Err(MediaError::Mismatch)
        ));
        assert!(matches!(
            variants(b"<svg onload=alert(1)>", "image/png"),
            Err(MediaError::Mismatch)
        ));
        assert!(matches!(
            variants(b"<html>", "text/html"),
            Err(MediaError::Unsupported)
        ));
        let mut cut = png(50, 50);
        cut.truncate(60);
        assert!(variants(&cut, "image/png").is_err());
    }

    #[test]
    fn a_decompression_bomb_is_refused_before_decoding() {
        // A valid PNG header claiming 50000 × 50000 pixels.
        let mut bomb = png(1, 1);
        bomb[16..20].copy_from_slice(&50_000u32.to_be_bytes());
        bomb[20..24].copy_from_slice(&50_000u32.to_be_bytes());
        assert!(matches!(
            variants(&bomb, "image/png"),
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
