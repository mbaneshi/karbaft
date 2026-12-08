//! Colour maths for the derivation: sRGB hex, OKLab/OKLCH (Björn Ottosson's
//! matrices) and the WCAG 2.x contrast ratio. Pure functions, no I/O.
//!
//! Contrast is always measured on the 8-bit colour that is emitted, so a
//! verdict can never pass on a value the browser rounds differently.

use std::fmt;

/// An 8-bit sRGB colour, as written to CSS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// A colour in OKLCH: lightness 0–1, chroma ≥ 0, hue in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Oklch {
    pub const fn new(l: f64, c: f64, h: f64) -> Oklch {
        Oklch { l, c, h }
    }

    /// The nearest displayable colour: chroma is reduced (hue and lightness
    /// kept) until the colour fits in sRGB, then rounded to 8 bits.
    pub fn to_rgb(self) -> Rgb {
        let l = self.l.clamp(0.0, 1.0);
        let (lo, hi) = (0.0, self.c.max(0.0));
        if in_gamut(l, hi, self.h) {
            return to_rgb8(oklch_to_linear(l, hi, self.h));
        }
        let (mut lo, mut hi) = (lo, hi);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if in_gamut(l, mid, self.h) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        to_rgb8(oklch_to_linear(l, lo, self.h))
    }

    pub fn with_l(self, l: f64) -> Oklch {
        Oklch { l, ..self }
    }

    pub fn with_c(self, c: f64) -> Oklch {
        Oklch { c, ..self }
    }
}

impl Rgb {
    /// `#rrggbb` (either case); anything else is `None`.
    pub fn parse(hex: &str) -> Option<Rgb> {
        let h = hex.strip_prefix('#')?;
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(h, 16).ok()?;
        Some(Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
    }

    pub const WHITE: Rgb = Rgb(255, 255, 255);
    pub const BLACK: Rgb = Rgb(0, 0, 0);

    pub fn to_oklch(self) -> Oklch {
        let [r, g, b] = [self.0, self.1, self.2].map(|c| to_linear(f64::from(c) / 255.0));
        let (l, a, bb) = linear_to_oklab(r, g, b);
        let c = (a * a + bb * bb).sqrt();
        let h = if c < 1e-6 {
            0.0
        } else {
            bb.atan2(a).to_degrees().rem_euclid(360.0)
        };
        Oklch { l, c, h }
    }

    /// WCAG relative luminance.
    pub fn luminance(self) -> f64 {
        let [r, g, b] = [self.0, self.1, self.2].map(|c| to_linear(f64::from(c) / 255.0));
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// `#rrggbb` with `alpha` (0–1) as `#rrggbbaa`.
    pub fn with_alpha(self, alpha: f64) -> String {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("{self}{a:02x}")
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// The WCAG 2.x contrast ratio (1–21) of two opaque colours.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (a.luminance(), b.luminance());
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Rounds a ratio down to two decimals for display, so a shown "4.50"
/// never hides a 4.499.
pub fn shown(ratio: f64) -> f64 {
    (ratio * 100.0).floor() / 100.0
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn linear_to_oklab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let l = 0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b;
    let m = 0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b;
    let s = 0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    (
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    )
}

fn oklch_to_linear(l: f64, c: f64, h: f64) -> (f64, f64, f64) {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    (
        4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
        -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3,
    )
}

fn in_gamut(l: f64, c: f64, h: f64) -> bool {
    let (r, g, b) = oklch_to_linear(l, c, h);
    const E: f64 = 1e-4;
    [r, g, b].iter().all(|v| (-E..=1.0 + E).contains(v))
}

fn to_rgb8((r, g, b): (f64, f64, f64)) -> Rgb {
    let q = |c: f64| (from_linear(c.clamp(0.0, 1.0)) * 255.0).round() as u8;
    Rgb(q(r), q(g), q(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_hex() {
        assert_eq!(Rgb::parse("#16235A"), Some(Rgb(0x16, 0x23, 0x5a)));
        assert_eq!(Rgb(0x16, 0x23, 0x5a).to_string(), "#16235a");
        for bad in ["16235A", "#16235", "#16235AZ", "#GGGGGG", "red"] {
            assert_eq!(Rgb::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn oklch_round_trips_8_bit_colours() {
        for hex in [
            "#16235a", "#c8553d", "#006b70", "#ffffff", "#000000", "#f5d547", "#808080",
        ] {
            let c = Rgb::parse(hex).unwrap();
            assert_eq!(c.to_oklch().to_rgb(), c, "{hex}");
        }
    }

    #[test]
    fn contrast_matches_wcag_reference_values() {
        assert!((contrast(Rgb::WHITE, Rgb::BLACK) - 21.0).abs() < 1e-9);
        // #767676 on white is the classic 4.54:1.
        assert_eq!(shown(contrast(Rgb(0x76, 0x76, 0x76), Rgb::WHITE)), 4.54);
        assert_eq!(contrast(Rgb::WHITE, Rgb::WHITE), 1.0);
    }

    #[test]
    fn out_of_gamut_keeps_hue_and_lightness() {
        let wild = Oklch::new(0.7, 0.5, 30.0).to_rgb().to_oklch();
        assert!((wild.l - 0.7).abs() < 0.01, "{wild:?}");
        assert!((wild.h - 30.0).abs() < 3.0, "{wild:?}");
    }

    #[test]
    fn alpha_hex() {
        assert_eq!(Rgb(10, 12, 24).with_alpha(0.45), "#0a0c1873");
    }
}
