//! The checked shape of a drafted post: the input of
//! `content.post.publish_new`. The model files it as one tool call, and the
//! same check runs in the dry run and again at execution.
//!
//! Not checked here, because it needs the database or the run: that each
//! source is a public record, that the draft's numbers are in those records
//! ([`crate::claims`]), and that no post already has this title or body.
//! Claims in words, tone and quality are the owner's to judge on the card.

use karb_core::sdk::{CommandError, FieldErrors};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const TITLE_CHARS: RangeInclusive<usize> = 5..=80;
pub const BODY_CHARS: RangeInclusive<usize> = 300..=1500;
pub const MAX_SOURCES: usize = 12;
/// The least share of Persian letters in title and body together, percent.
const PERSIAN_PERCENT: usize = 70;
/// The record types a source may name. The first two can be the subject.
pub const SOURCE_TYPES: [&str; 3] = ["shop_product", "service", "faq_item"];

/// What the inbox card says under the draft.
pub const CARD_NOTE: &str =
    "با تأیید شما، همین متن روی سایت منتشر می‌شود. درستی جمله‌ها را پیش از تأیید بخوانید.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    /// The title: one line, 5 to 80 characters, in Persian.
    pub title: String,
    /// The text: 300 to 1500 characters, plain paragraphs separated by a
    /// blank line.
    pub body: String,
    /// One entry for each record a claim came from, as `type:id`.
    pub sources: Vec<String>,
}

/// `type` and `id` of a source written as `type:id`, for an allowed type.
pub fn source(s: &str) -> Option<(&str, &str)> {
    let (kind, id) = s.split_once(':')?;
    let plain = !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (SOURCE_TYPES.contains(&kind) && plain).then_some((kind, id))
}

/// Arabic yeh and kaf written as Persian ones, edges trimmed, one kind of
/// line break.
fn normalise(s: &str) -> String {
    s.replace("\r\n", "\n")
        .trim()
        .chars()
        .map(|c| match c {
            '\u{064A}' | '\u{0649}' => 'ی',
            '\u{0643}' => 'ک',
            c => c,
        })
        .collect()
}

fn mostly_persian(text: &str) -> bool {
    let letters = text.chars().filter(|c| c.is_alphabetic());
    let (mut all, mut persian) = (0, 0);
    for c in letters {
        all += 1;
        if ('\u{0600}'..='\u{06FF}').contains(&c) {
            persian += 1;
        }
    }
    all > 0 && persian * 100 >= all * PERSIAN_PERCENT
}

pub(crate) fn digit(c: char) -> Option<char> {
    let n = match c {
        '0'..='9' => c as u32 - '0' as u32,
        '۰'..='۹' => c as u32 - '۰' as u32,
        '٠'..='٩' => c as u32 - '٠' as u32,
        _ => return None,
    };
    char::from_digit(n, 10)
}

/// Whether a run of digits reads as a phone or a card number. Prices are
/// written with a thousands mark, which ends a run, and never start with 0.
fn is_number_of_a_person(digits: &str, plus: bool) -> bool {
    let n = digits.len();
    let mobile = ["90", "91", "92", "93", "99"];
    (digits.starts_with('0') && (10..=14).contains(&n))
        || (plus && n >= 10)
        || (n == 12 && digits.starts_with("98"))
        || (n == 10 && mobile.iter().any(|p| digits.starts_with(p)))
        || n == 16
}

fn has_phone_or_card(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if digit(chars[i]).is_none() {
            i += 1;
            continue;
        }
        let plus = chars[..i].iter().rev().find(|c| **c != '(') == Some(&'+');
        let mut digits = String::new();
        while i < chars.len() {
            if let Some(d) = digit(chars[i]) {
                digits.push(d);
                i += 1;
                continue;
            }
            // Up to two marks may stand between the groups of one number.
            let marks = chars[i..]
                .iter()
                .take_while(|c| matches!(c, ' ' | '-' | '.' | '(' | ')' | '\u{a0}' | '\u{200c}'))
                .count();
            if (1..=2).contains(&marks) && chars.get(i + marks).copied().and_then(digit).is_some() {
                i += marks;
                continue;
            }
            break;
        }
        // A price in rial can look like a mobile number without its zero.
        let after: String = chars[i..].iter().take(8).collect();
        let money = ["ریال", "تومان"]
            .iter()
            .any(|unit| after.trim_start().starts_with(unit));
        let price = money && !plus && digits.len() == 10 && !digits.starts_with('0');
        if !price && is_number_of_a_person(&digits, plus) {
            return true;
        }
    }
    false
}

fn has_email(text: &str) -> bool {
    text.split_whitespace().any(|word| {
        word.split_once('@').is_some_and(|(name, domain)| {
            !name.is_empty()
                && domain
                    .split_once('.')
                    .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
        })
    })
}

fn has_placeholder(text: &str) -> bool {
    ["[PHONE_", "[EMAIL_", "[CARD_"]
        .iter()
        .any(|p| text.contains(p))
}

fn has_link(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["http:", "https:", "www.", "]("]
        .iter()
        .any(|p| lower.contains(p))
}

fn has_markup(text: &str) -> bool {
    text.contains("**")
        || text.contains("__")
        || text.contains('`')
        || text.lines().any(|l| l.trim_start().starts_with('#'))
        || text.split('<').skip(1).any(|after| {
            after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!')
        })
}

/// The draft as it is stored, or every field that is wrong. Never quotes the
/// draft in a message.
pub fn check(draft: Draft) -> Result<Draft, CommandError> {
    let title = normalise(&draft.title);
    let body = normalise(&draft.body);
    let mut errors = FieldErrors::default();
    let mut refuse = |field: &str, code: &str, message: &str| {
        errors.insert(field.to_owned(), code.to_owned(), message.to_owned());
    };

    if !TITLE_CHARS.contains(&title.chars().count()) || title.contains('\n') {
        refuse(
            "/title",
            "content.title_length",
            "عنوان باید یک سطر و بین ۵ تا ۸۰ نویسه باشد.",
        );
    }
    if !BODY_CHARS.contains(&body.chars().count()) {
        refuse(
            "/body",
            "content.body_length",
            "متن باید بین ۳۰۰ تا ۱۵۰۰ نویسه باشد.",
        );
    }
    if !mostly_persian(&format!("{title} {body}")) {
        refuse("/body", "content.not_persian", "نوشته باید فارسی باشد.");
    }
    for (field, text) in [("/title", &title), ("/body", &body)] {
        if has_placeholder(text) {
            refuse(
                field,
                "content.placeholder",
                "در متن نشانه‌ای مانده که جای اطلاعات پنهان‌شده است.",
            );
        }
        if has_email(text) || has_phone_or_card(text) {
            refuse(
                field,
                "content.personal_data",
                "متن نباید شماره تلفن، ایمیل یا شماره کارت داشته باشد.",
            );
        }
        if has_link(text) {
            refuse(field, "content.link", "متن نباید پیوند داشته باشد.");
        }
        if has_markup(text) {
            refuse(
                field,
                "content.markup",
                "متن باید ساده باشد، بدون تیتر، ستاره یا کد.",
            );
        }
    }

    let sources = &draft.sources;
    if sources.is_empty()
        || sources.len() > MAX_SOURCES
        || sources.iter().any(|s| source(s).is_none())
    {
        refuse(
            "/sources",
            "content.source_format",
            "منبع‌های نوشته درست ثبت نشده است.",
        );
    } else if !sources
        .iter()
        .filter_map(|s| source(s))
        .any(|(kind, _)| kind != "faq_item")
    {
        refuse(
            "/sources",
            "content.no_subject_source",
            "نوشته باید از خود کالا یا خدمت منبع داشته باشد.",
        );
    }

    if errors.is_empty() {
        Ok(Draft {
            title,
            body,
            sources: draft.sources,
        })
    } else {
        Err(CommandError::Invalid(errors))
    }
}
