//! Device, OS and browser families from a user agent, at request time. Only
//! the family names leave this module; the string itself is never kept.

use crate::analytics::is_bot;

/// `(device class, os family, browser family)`, all stable lowercase keys
/// (the [`crate::api::bazdid::DeviceClass`] values and the families listed
/// on [`crate::api::bazdid::Devices`]).
pub fn classify(ua: Option<&str>) -> (&'static str, &'static str, &'static str) {
    if is_bot(ua) {
        return ("bot", "other", "other");
    }
    let ua = ua.unwrap_or_default().to_ascii_lowercase();
    let has = |s: &str| ua.contains(s);

    // iPadOS 13+ claims to be a Mac; nothing in the string tells them apart.
    let os = if has("android") {
        "android"
    } else if has("iphone") || has("ipad") || has("ipod") {
        "ios"
    } else if has("windows") {
        "windows"
    } else if has("mac os x") || has("macintosh") {
        "macos"
    } else if has("linux") || has("x11") || has("cros") {
        "linux"
    } else {
        "other"
    };

    let device = if has("ipad") || has("tablet") || (has("android") && !has("mobile")) {
        "tablet"
    } else if has("mobi") || has("iphone") || has("ipod") || has("android") {
        "phone"
    } else if matches!(os, "windows" | "macos" | "linux") {
        "desktop"
    } else {
        "unknown"
    };

    let browser = if has("samsungbrowser") {
        "samsung"
    } else if has("edg/") || has("edga/") || has("edgios/") {
        "edge"
    } else if has("opr/") || has("opera") {
        "other"
    } else if has("firefox/") || has("fxios/") {
        "firefox"
    } else if has("chrome/") || has("crios/") || has("chromium/") {
        "chrome"
    } else if has("safari/") {
        "safari"
    } else {
        "other"
    };

    (device, os, browser)
}

/// Screen-width bucket in CSS pixels.
pub fn screen_bucket(width: u32) -> &'static str {
    match width {
        0..=359 => "0-359",
        360..=479 => "360-479",
        480..=767 => "480-767",
        768..=1023 => "768-1023",
        1024..=1279 => "1024-1279",
        _ => "1280-",
    }
}

/// Histogram bucket of the seconds a page view was visible.
pub fn time_bucket(seconds: u32) -> &'static str {
    match seconds {
        0..=9 => "0-9",
        10..=29 => "10-29",
        30..=59 => "30-59",
        60..=179 => "60-179",
        180..=599 => "180-599",
        _ => "600-",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_agents() {
        let cases = [
            (
                "Mozilla/5.0 (Linux; Android 14; SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/25.0 Chrome/121.0 Mobile Safari/537.36",
                ("phone", "android", "samsung"),
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
                ("phone", "ios", "safari"),
            ),
            (
                "Mozilla/5.0 (iPad; CPU OS 16_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/120.0 Mobile/15E148 Safari/604.1",
                ("tablet", "ios", "chrome"),
            ),
            (
                "Mozilla/5.0 (Linux; Android 13; Tab) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36",
                ("tablet", "android", "chrome"),
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0",
                ("desktop", "windows", "edge"),
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15",
                ("desktop", "macos", "safari"),
            ),
            (
                "Mozilla/5.0 (X11; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0",
                ("desktop", "linux", "firefox"),
            ),
            ("Googlebot/2.1", ("bot", "other", "other")),
            ("SomethingElse/1.0", ("unknown", "other", "other")),
        ];
        for (ua, want) in cases {
            assert_eq!(classify(Some(ua)), want, "{ua}");
        }
        assert_eq!(classify(None).0, "bot");
    }

    #[test]
    fn buckets() {
        assert_eq!(screen_bucket(0), "0-359");
        assert_eq!(screen_bucket(390), "360-479");
        assert_eq!(screen_bucket(1920), "1280-");
        assert_eq!(time_bucket(5), "0-9");
        assert_eq!(time_bucket(4000), "600-");
    }
}
