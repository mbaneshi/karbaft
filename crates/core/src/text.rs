//! Persian text rules (ADR 0004). On save only Arabic yeh/kaf variants are
//! fixed; everything else is stored as typed. Search and uniqueness use
//! `search_key`, which normalizes aggressively.

/// A language a site can publish in (ADR 0028). A closed list: each carries
/// its own save rule, and adding one is a code change.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Fa,
    Ar,
    En,
    /// European Portuguese.
    Pt,
}

impl Lang {
    pub fn as_str(self) -> &'static str {
        match self {
            Lang::Fa => "fa",
            Lang::Ar => "ar",
            Lang::En => "en",
            Lang::Pt => "pt",
        }
    }
}

/// The Persian save rule: ي (U+064A) and ى (U+0649) become ی (U+06CC); ك
/// (U+0643) becomes ک (U+06A9).
pub fn normalize_on_save(s: &str) -> String {
    normalize_on_save_in(Lang::Fa, s)
}

/// The save rule of `lang`. Only Persian rewrites letters; Arabic and English
/// are stored exactly as typed.
pub fn normalize_on_save_in(lang: Lang, s: &str) -> String {
    if lang != Lang::Fa {
        return s.to_owned();
    }
    s.chars()
        .map(|c| match c {
            '\u{064A}' | '\u{0649}' => '\u{06CC}',
            '\u{0643}' => '\u{06A9}',
            other => other,
        })
        .collect()
}

/// Lossy key for search and uniqueness: never shown to users.
pub fn search_key(s: &str) -> String {
    let mapped: String = normalize_on_save(s)
        .chars()
        .filter_map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_digit(c as u32 - 0x06F0, 10),
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            '\u{200C}' | '\u{0640}' => None,
            '\u{0629}' => Some('\u{0647}'),
            '\u{0623}' | '\u{0625}' | '\u{0622}' => Some('\u{0627}'),
            other => Some(other),
        })
        .collect();
    mapped
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The site's base language on the caller's connection: the `languages`
/// group's `base`, or Persian when there is no row or it cannot be read.
pub async fn base_lang_in(conn: &mut sqlx::SqliteConnection) -> anyhow::Result<Lang> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'languages'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
        .and_then(|v| serde_json::from_value(v.get("base")?.clone()).ok())
        .unwrap_or_default())
}
