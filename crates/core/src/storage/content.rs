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

/// Files an owner may publish besides pictures: a document to download,
/// a video and a sound to play. Each is recognised by its first bytes
/// ([`is_type`]), never by its name or the type the browser declared.
pub const FILE_TYPES: &[&str] = &[
    "application/pdf",
    "video/mp4",
    "video/webm",
    "audio/mpeg",
    "audio/mp4",
    "audio/ogg",
];

/// What public media may be: a picture or one of [`FILE_TYPES`].
pub fn public_type(content_type: &str) -> bool {
    IMAGE_TYPES.contains(&content_type) || FILE_TYPES.contains(&content_type)
}

/// A video or a sound: played in place by the browser's own player.
pub fn playable(content_type: &str) -> bool {
    FILE_TYPES.contains(&content_type) && content_type != "application/pdf"
}

/// True when `bytes` begin as a file of `content_type` (one of
/// [`FILE_TYPES`]) does.
pub fn is_type(bytes: &[u8], content_type: &str) -> bool {
    let at = |from: usize, want: &[u8]| bytes.get(from..from + want.len()) == Some(want);
    match content_type {
        "application/pdf" => at(0, b"%PDF-"),
        "video/mp4" | "audio/mp4" => at(4, b"ftyp"),
        "video/webm" => {
            at(0, &[0x1A, 0x45, 0xDF, 0xA3])
                && bytes[..bytes.len().min(64)]
                    .windows(4)
                    .any(|w| w == b"webm")
        }
        "audio/mpeg" => {
            at(0, b"ID3") || (bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0)
        }
        "audio/ogg" => at(0, b"OggS"),
        _ => false,
    }
}

/// True when an MP4 file says where it was recorded. Walks the top-level
/// boxes and looks inside the descriptive ones (`moov`, `udta`, `meta`)
/// for the three ways a recorder writes a place. The place cannot be taken
/// out without rewriting the file, so such a file is refused.
pub fn mp4_has_location(bytes: &[u8]) -> bool {
    const MARKS: [&[u8]; 3] = [b"\xA9xyz", b"loci", b"location.ISO6709"];
    let mut at = 0usize;
    while let Some(head) = bytes.get(at..at + 8) {
        let size = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as u64;
        let (size, body) = match size {
            0 => ((bytes.len() - at) as u64, at + 8),
            1 => match bytes.get(at + 8..at + 16) {
                Some(b) => (u64::from_be_bytes(b.try_into().unwrap_or([0; 8])), at + 16),
                None => return false,
            },
            n => (n, at + 8),
        };
        let end = (at as u64).saturating_add(size).min(bytes.len() as u64) as usize;
        if end <= body {
            return false;
        }
        if matches!(&head[4..8], b"moov" | b"udta" | b"meta")
            && MARKS
                .iter()
                .any(|m| bytes[body..end].windows(m.len()).any(|w| w == *m))
        {
            return true;
        }
        at = end;
    }
    false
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

    fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        b.extend_from_slice(kind);
        b.extend_from_slice(body);
        b
    }

    #[test]
    fn a_public_file_is_known_by_its_first_bytes() {
        let mp4 = boxed(b"ftyp", b"isom\0\0\0\0");
        let webm = [
            &[0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x82, 0x84][..],
            b"webm",
        ]
        .concat();
        let good: [(&str, &[u8]); 7] = [
            ("application/pdf", b"%PDF-1.7\n"),
            ("video/mp4", &mp4),
            ("audio/mp4", &mp4),
            ("video/webm", &webm),
            ("audio/mpeg", b"ID3\x04\0"),
            ("audio/mpeg", &[0xFF, 0xFB, 0x90, 0x00]),
            ("audio/ogg", b"OggS\0\x02"),
        ];
        for (ct, bytes) in good {
            assert!(is_type(bytes, ct), "{ct}");
            assert!(public_type(ct) && FILE_TYPES.contains(&ct));
        }
        // A page or a drawing under another name is not that type.
        let pages: [&[u8]; 4] = [
            b"<!doctype html><script>1</script>",
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
            b"",
            b"PK\x03\x04",
        ];
        for ct in FILE_TYPES {
            for bytes in pages {
                assert!(!is_type(bytes, ct), "{ct}");
            }
        }
        // A Matroska file that is not WebM, and types that are never public.
        assert!(!is_type(
            &[0x1A, 0x45, 0xDF, 0xA3, b'm', b'a', b't', b'r'],
            "video/webm"
        ));
        for ct in [
            "text/html",
            "image/svg+xml",
            "application/zip",
            "video/quicktime",
        ] {
            assert!(!public_type(ct), "{ct}");
            assert!(!is_type(b"%PDF-", ct));
        }
        assert!(playable("video/mp4") && playable("audio/ogg"));
        assert!(!playable("application/pdf") && !playable("image/png"));
    }

    #[test]
    fn an_mp4_that_says_where_it_was_recorded_is_found() {
        let ftyp = boxed(b"ftyp", b"isom\0\0\0\0");
        let mdat = boxed(b"mdat", b"frames \xA9xyz loci are only picture data here");
        let plain = boxed(b"moov", &boxed(b"mvhd", &[0; 20]));
        let clean = [ftyp.clone(), plain, mdat.clone()].concat();
        assert!(!mp4_has_location(&clean));

        let place = b"\0\x12\x15\xC7+35.6892+051.3890/";
        let xyz = boxed(b"moov", &boxed(b"udta", &boxed(b"\xA9xyz", place)));
        assert!(mp4_has_location(
            &[ftyp.clone(), mdat.clone(), xyz].concat()
        ));
        let loci = boxed(b"moov", &boxed(b"udta", &boxed(b"loci", &[0; 24])));
        assert!(mp4_has_location(
            &[ftyp.clone(), loci, mdat.clone()].concat()
        ));
        let keys = boxed(
            b"moov",
            &boxed(b"meta", b"mdtacom.apple.quicktime.location.ISO6709"),
        );
        assert!(mp4_has_location(&[ftyp.clone(), keys].concat()));
        let top = boxed(b"udta", &boxed(b"\xA9xyz", place));
        assert!(mp4_has_location(&[ftyp, top].concat()));

        // Broken sizes end the walk; they never panic.
        assert!(!mp4_has_location(&[0, 0, 0, 1, b'm', b'o', b'o', b'v']));
        assert!(!mp4_has_location(&[
            0, 0, 0, 4, b'm', b'o', b'o', b'v', 1, 2
        ]));
        assert!(!mp4_has_location(b""));
    }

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
