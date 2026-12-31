//! The site's logo, made small for a template page.

/// The largest stored logo read, and the side it is drawn from.
pub const LOGO_BYTES: u64 = 8 * 1024 * 1024;
const LOGO_SIDE: u32 = 320;

/// A logo as a small PNG; `None` when it cannot be read as a picture.
pub fn small_logo(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let small = reader.decode().ok()?.thumbnail(LOGO_SIDE, LOGO_SIDE);
    let mut png = std::io::Cursor::new(Vec::new());
    small.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(png.into_inner())
}
