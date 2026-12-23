//! Every message the hub itself sends to a chat. Short, polite Persian.
//!
//! These never include the user's text, a site's error text or a token. The
//! only values interpolated are configured site ids and a validated review URL.

use crate::site::SiteError;
use karb_core::jalali::persian_digits;

pub const WELCOME: &str = "سلام! برای اتصال به سایت خود، یک کد اتصال از پیشخوان سایت بگیرید و همین‌جا بفرستید.\nراهنما: /help";

pub const HELP: &str = "راهنما:\n\
/sites  فهرست سایت‌های متصل\n\
/use N  انتخاب سایت شماره N\n\
/unlink  قطع اتصال سایت انتخاب‌شده\n\
برای اتصال، یک کد اتصال از پیشخوان سایت بگیرید و همین‌جا بفرستید.";

pub const NOT_LINKED: &str =
    "هنوز به سایتی متصل نیستید. لطفاً از پیشخوان سایت خود یک کد اتصال بگیرید و همین‌جا بفرستید.";

pub const USE_BAD_INDEX: &str =
    "این شماره در فهرست نیست. فهرست سایت‌ها را با /sites ببینید و دوباره امتحان کنید.";

pub const RATE_LIMITED_USER: &str =
    "پیام‌های شما در این دقیقه زیاد شده است. لطفاً کمی صبر کنید و دوباره بفرستید.";

/// The only answer to a Bale user outside `allowed_users` (when that list is
/// set): no command, code or message of theirs reaches a site.
pub const PRIVATE_BOT: &str = "این ربات فعلاً خصوصی است و فقط به صاحب آن پاسخ می‌دهد.";

const INVALID_CODE: &str =
    "این کد اتصال معتبر نیست یا منقضی شده است. لطفاً از پیشخوان یک کد تازه بگیرید.";

/// Sent at startup for an update that was mid-flight when the hub stopped.
pub const RESEND: &str = "پیام قبلی شما پردازش نشد، چون ربات در همان لحظه راه‌اندازی دوباره شد. لطفاً پیامتان را دوباره بفرستید.";

pub fn linked(site: &str) -> String {
    format!("اتصال به سایت «{site}» برقرار شد. از این پس می‌توانید پیام بفرستید.")
}

pub fn using(site: &str) -> String {
    format!("از این پس پیام‌های شما به سایت «{site}» فرستاده می‌شود.")
}

pub fn unlinked(site: &str) -> String {
    format!(
        "اتصال این ربات به سایت «{site}» حذف شد. برای باطل‌کردن کامل آن، می‌توانید در پیشخوان سایت هم اتصال را لغو کنید."
    )
}

fn numbered(sites: &[String], selected: Option<usize>) -> String {
    sites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if selected == Some(i) {
                format!("{}. {s} (انتخاب‌شده)", i + 1)
            } else {
                format!("{}. {s}", i + 1)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Several links and none chosen, or the chosen link is gone (the site
/// reported it revoked or expired): never pick a default. Worded to fit one remaining link too.
pub fn choose_site(sites: &[String]) -> String {
    format!(
        "مشخص نیست پیام شما به کدام سایت برود. لطفاً با /use N سایت را انتخاب کنید:\n{}",
        numbered(sites, None)
    )
}

/// `/sites`; `selected` is the 0-based index of the chosen link.
pub fn sites_list(sites: &[String], selected: Option<usize>) -> String {
    format!(
        "سایت‌های متصل:\n{}\nبرای انتخاب: /use N",
        numbered(sites, selected)
    )
}

/// Sent after the reply when the site proposed a change.
pub fn changeset_proposed(review_url: Option<&str>) -> String {
    let base = "یک تغییر پیشنهاد شد. این تغییر پس از تأیید شما در پیشخوان اعمال می‌شود.";
    match review_url {
        Some(url) => format!("{base}\nبرای بررسی و تأیید: {url}"),
        None => base.to_string(),
    }
}

/// The answer was stopped half-way: that it is unfinished, and what it took
/// from the wallet as far as the site could say.
fn stopped(charged_rial: Option<u64>) -> String {
    let cost = match charged_rial {
        Some(0) => "برای این پیام چیزی از کیف پول کم نشد.".to_owned(),
        Some(rial) => format!("برای این پیام {} ریال از کیف پول کم شد.", grouped(rial)),
        None => "مبلغ کم‌شده از کیف پول را اینجا نمی‌توان گفت؛ آن را در پیشخوان ببینید.".to_owned(),
    };
    format!(
        "مدیر سایت دستیار را وسط کار متوقف کرد و پاسخ شما کامل نشد. {cost} پس از راه‌اندازی دوباره، پیامتان را دوباره بفرستید."
    )
}

/// `12000` as `۱۲٬۰۰۰`.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('٬');
        }
        out.push(c);
    }
    persian_digits(&out)
}

/// One fixed message per site failure.
pub fn site_error(e: SiteError) -> String {
    match e {
        SiteError::InvalidCode => INVALID_CODE,
        SiteError::LinkRevoked => {
            "اتصال شما به این سایت پایان یافته است (منقضی یا لغو شده). لطفاً از پیشخوان یک کد اتصال تازه بگیرید و همین‌جا بفرستید."
        }
        SiteError::Forbidden => {
            "حساب شما در این سایت اجازهٔ استفاده از دستیار را ندارد. لطفاً از مدیر سایت بخواهید این دسترسی را به شما بدهد."
        }
        SiteError::WalletRequired => {
            "برای گفت‌وگو با این سایت، ابتدا باید کیف پول آن در پیشخوان فعال شود."
        }
        SiteError::TurnInProgress => {
            "پیام قبلی شما هنوز در حال پاسخ‌گرفتن است. لطفاً کمی بعد دوباره بفرستید."
        }
        SiteError::InsufficientFunds => {
            "موجودی کیف پول کافی نیست. لطفاً از پیشخوان آن را شارژ کنید و دوباره بفرستید."
        }
        SiteError::RateLimited => {
            "در این لحظه درخواست‌ها زیاد است. لطفاً چند دقیقه بعد دوباره امتحان کنید."
        }
        SiteError::Unavailable => "سایت فعلاً در دسترس نیست. لطفاً کمی بعد دوباره امتحان کنید.",
        SiteError::ConversationNotFound => {
            "گفت‌وگوی قبلی دیگر در دسترس نیست و گفت‌وگوی تازه‌ای آغاز می‌شود. لطفاً پیامتان را دوباره بفرستید."
        }
        SiteError::AiOff => {
            "هوش مصنوعی در تنظیمات این سایت خاموش است. مدیر سایت می‌تواند آن را از پیشخوان روشن کند."
        }
        SiteError::NoLocalModel => {
            "این سایت فقط از مدل محلی استفاده می‌کند و آن مدل هنوز راه‌اندازی نشده است. لطفاً به مدیر سایت خبر بدهید."
        }
        SiteError::Paused => {
            "دستیار این سایت را مدیر سایت فعلاً متوقف کرده است. پس از راه‌اندازی دوباره، پیامتان را بفرستید."
        }
        SiteError::Stopped { charged_rial } => return stopped(charged_rial),
        SiteError::Other => "مشکلی پیش آمد و پیام شما پردازش نشد. لطفاً دوباره امتحان کنید.",
    }
    .to_string()
}
