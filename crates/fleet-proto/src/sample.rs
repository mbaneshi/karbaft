//! What a sample site says about itself, and what the control room looks for
//! before it sends a visitor there. Two programs read these, often of two
//! releases: a changed text takes every older demo down.

/// The line a sample site shows, per language.
pub const LINE_FA: &str = "این سایت نمونه است و برای نمایش ساخته شده";
pub const LINE_AR: &str = "هذا موقع تجريبي أُنشئ للعرض";
pub const LINE_EN: &str = "This is a sample site, made for demonstration";
pub const LINE_PT: &str = "Este é um site de exemplo, criado para demonstração";
pub const LINES: [&str; 4] = [LINE_FA, LINE_AR, LINE_EN, LINE_PT];

/// The answer header, with [`INTAKE_DISCARDED`] as its value, by which a
/// public sample says it keeps nothing a visitor sends.
pub const INTAKE_HEADER: &str = "x-karb-sample-intake";
pub const INTAKE_DISCARDED: &str = "discarded";
