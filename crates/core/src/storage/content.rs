//! Content-type and file-name safety.
//!
//! A declared content type is only a label the uploader chose, so nothing
//! here trusts it to be harmless: every download is served with
//! `X-Content-Type-Options: nosniff`, and only raster images
//! ([`inline_safe`]) are ever shown inline. Everything else, HTML and SVG
//! included, is an attachment, so a stored file can never run script on the
//! site's origin. Media (images for the public site) must also decode as the
//! image it claims to be ([`super::media`]).

/// Raster image types the media helpers decode and the site shows inline.
pub const IMAGE_TYPES: &[&str] = &["image/jpeg", "image/png", "image/webp", "image/gif"];

/// Normalises a declared type to `type/subtype` in lower case, without
/// parameters; anything malformed becomes `application/octet-stream`.
pub fn normalize_type(declared: &str) -> String {
    let base = declared
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let ok = base.len() <= 100
        && base.split_once('/').is_some_and(|(t, s)| {
            let tok = |x: &str| {
                !x.is_empty()
                    && x.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-' | b'_')
                    })
            };
            tok(t) && tok(s)
        });
    if ok {
        base
    } else {
        "application/octet-stream".to_owned()
    }
}

/// True for the types a browser may render inline without running script.
pub fn inline_safe(content_type: &str) -> bool {
    IMAGE_TYPES.contains(&content_type)
}

/// The type a download is served with: the stored one when it is a safe
/// inline image or a plain data type, otherwise `application/octet-stream`
/// (so even an attachment is never handed to the browser as HTML).
pub fn served_type(content_type: &str) -> &str {
    const ACTIVE: &[&str] = &[
        "text/html",
        "application/xhtml+xml",
        "image/svg+xml",
        "text/xml",
        "application/xml",
        "text/javascript",
        "application/javascript",
        "application/x-shockwave-flash",
        "multipart/x-mixed-replace",
    ];
    if ACTIVE.contains(&content_type) {
        "application/octet-stream"
    } else {
        content_type
    }
}

/// A display name: no path, no control or bidi-override characters, at
/// most 200 characters; empty becomes `file`. Persian names are kept.
pub fn safe_filename(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = last
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(
                    c,
                    '\u{200e}'
                        | '\u{200f}'
                        | '\u{202a}'..='\u{202e}'
                        | '\u{2066}'..='\u{2069}'
                        | '"'
                        | '<'
                        | '>'
                        | ':'
                        | '*'
                        | '?'
                        | '|'
                )
        })
        .take(200)
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        "file".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// `Content-Disposition` for `filename`: an ASCII fallback plus the UTF-8
/// name (RFC 6266 / 5987).
pub fn content_disposition(inline: bool, filename: &str) -> String {
    let name = safe_filename(filename);
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ' | '(' | ')') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = name
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    let kind = if inline { "inline" } else { "attachment" };
    format!("{kind}; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_are_normalised() {
        assert_eq!(normalize_type("Image/PNG; charset=x"), "image/png");
        assert_eq!(normalize_type("text/html"), "text/html");
        for bad in [
            "",
            "png",
            "a/b/c",
            "text/ht ml",
            "x/\"y\"",
            "image/png\r\nX: y",
        ] {
            assert_eq!(normalize_type(bad), "application/octet-stream", "{bad:?}");
        }
    }

    #[test]
    fn active_types_are_never_served_as_themselves() {
        for t in ["text/html", "image/svg+xml", "application/javascript"] {
            assert_eq!(served_type(t), "application/octet-stream");
            assert!(!inline_safe(t));
        }
        assert_eq!(served_type("application/pdf"), "application/pdf");
        assert!(inline_safe("image/png"));
    }

    #[test]
    fn filenames_lose_paths_and_tricks() {
        assert_eq!(safe_filename("../../etc/passwd"), "passwd");
        assert_eq!(safe_filename("C:\\x\\evil.exe"), "evil.exe");
        assert_eq!(safe_filename("a\u{202e}gpj.exe"), "agpj.exe");
        assert_eq!(safe_filename("..."), "file");
        assert_eq!(safe_filename("فاکتور ۱۴۰۳.pdf"), "فاکتور ۱۴۰۳.pdf");
        assert_eq!(safe_filename("a\"b\r\n.txt"), "ab.txt");
    }

    #[test]
    fn disposition_quotes_safely() {
        let d = content_disposition(false, "گزارش \"x\".pdf");
        assert!(d.starts_with("attachment; filename=\"_____ x.pdf\""), "{d}");
        assert!(d.contains("filename*=UTF-8''%DA%AF"), "{d}");
        assert!(!d.contains('\n'));
    }
}
