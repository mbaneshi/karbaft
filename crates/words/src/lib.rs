//! The public side's fixed words: the wording tables and days in words.

pub mod dates;
pub mod fa;
pub mod wording;
mod wording_pt;

/// The line a sample site shows, per language. The control room's demo check
/// looks for it.
pub const LINE_FA: &str = "این سایت نمونه است و برای نمایش ساخته شده";
pub const LINE_AR: &str = "هذا موقع تجريبي أُنشئ للعرض";
pub const LINE_EN: &str = "This is a sample site, made for demonstration";
pub const LINE_PT: &str = "Este é um site de exemplo, criado para demonstração";
