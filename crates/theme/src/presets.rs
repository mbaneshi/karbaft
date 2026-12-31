//! Built-in brand presets. Neutral names (the engine never names a
//! customer, FD-24); a customer's own brand is a custom pair.

use super::color::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    /// Persian label for the brand screen.
    pub label: &'static str,
    pub primary: Rgb,
    pub accent: Rgb,
}

/// Every built-in preset. The CI contrast gate derives each one at every
/// released derivation version.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "orosi",
        label: "ارسی (سرمه‌ای و آجری)",
        primary: Rgb(0x16, 0x23, 0x5a),
        accent: Rgb(0xc8, 0x55, 0x3d),
    },
    Preset {
        id: "firouzeh",
        label: "فیروزه (سبزآبی)",
        primary: Rgb(0x17, 0x32, 0x3a),
        accent: Rgb(0x00, 0x6b, 0x70),
    },
    Preset {
        id: "anar",
        label: "انار (زرشکی و طلایی)",
        primary: Rgb(0x5b, 0x1a, 0x2a),
        accent: Rgb(0xb0, 0x8d, 0x57),
    },
    Preset {
        id: "zafaran",
        label: "زعفران (سرمه‌ای و زرد روشن)",
        primary: Rgb(0x1f, 0x3a, 0x5f),
        accent: Rgb(0xf5, 0xd5, 0x47),
    },
    Preset {
        id: "sang",
        label: "سنگ (خاکستری و سبز)",
        primary: Rgb(0x2f, 0x33, 0x36),
        accent: Rgb(0x2e, 0x7d, 0x32),
    },
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}
