//! A trial, not on any menu or link: the booking's day and hour as choices
//! drawn from a small document (`choose.json`) over `appointment.find_slots`.
//! Today's booking page is unchanged, and sending goes to its `hold`.
//! See `docs/operations/ui-engine/booking-choice.md`.

use super::*;
use axum::extract::Query;
use chrono::Datelike as _;

const DOC: &str = include_str!("choose.json");

pub async fn page(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (slug, block_id) = (p["slug"].clone(), p["block_id"].clone());
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    // A site without appointments shows nothing.
    if !state.modules.is_enabled(MODULE) {
        return not_found(&state).await;
    }
    let (page, block) = match booking_block(&state, &slug, &block_id).await {
        Ok(Some(found)) => found,
        Ok(None) => return not_found(&state).await,
        Err(res) => return res,
    };
    let get = |k: &str| q.get(k).map(String::as_str);
    // `of` is the service the other choices were made for: another service
    // drops them (without a script they are sent along unchanged).
    // A block fixed to one service sends no `s`.
    let stale = matches!((get("of"), get("s")), (Some(of), Some(s)) if of != s);
    let query = BookingQuery::new(
        get("s"),
        get("p").filter(|_| !stale),
        get("d").filter(|_| !stale),
    )
    .with_page(get("w"));
    let view = block_view(&state, &page, &block, &query).await;
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(DOC) else {
        return server_error(&state, "booking choice document", &"not JSON");
    };
    let own = format!("{}/b/{}/{}/choose", lp(), page.slug, block.id);
    // The read's links for more days, pointed here instead of the page.
    let here = |key: &str| {
        let link = view.get_attr(key).ok()?.as_str()?.to_owned();
        Some(Value::from_safe_string(link.replacen(
            &page_path(&page.slug),
            &own,
            1,
        )))
    };
    // The calendar is the site's, not the page's: a Persian site's page in
    // another language names the days of the Jalali month.
    let labels = (state.live.base() == Lang::Fa && cur() != Lang::Fa).then(|| {
        let days = view.get_attr("days").ok();
        let days = days.and_then(|d| d.try_iter().ok()).into_iter().flatten();
        days.filter_map(|d| {
            let date = d.get_attr("date").ok()?.as_str()?.to_owned();
            let label = jalali_day(cur(), &date)?;
            Some((date, label))
        })
        .collect::<std::collections::BTreeMap<_, _>>()
    });
    let go = doc["go"][cur().as_str()].as_str().unwrap_or_default();
    page_ctx(
        &state,
        StatusCode::OK,
        "booking/choose.html",
        context! {
            booking => view.clone(),
            doc => Value::from(Serde(&doc)),
            go,
            labels => labels.map(|l| Value::from(Serde(&l))),
            own => href(own.clone()),
            earlier => here("earlier"),
            later => here("later"),
            block_id => &block.id,
        },
    )
    .await
}

/// A day of the Jalali month in a language that is not Persian: `Mon 8 Dey`.
fn jalali_day(lang: Lang, date: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Farvardin",
        "Ordibehesht",
        "Khordad",
        "Tir",
        "Mordad",
        "Shahrivar",
        "Mehr",
        "Aban",
        "Azar",
        "Dey",
        "Bahman",
        "Esfand",
    ];
    // Monday first.
    const AR: [&str; 7] = [
        "الاثنين",
        "الثلاثاء",
        "الأربعاء",
        "الخميس",
        "الجمعة",
        "السبت",
        "الأحد",
    ];
    const PT: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
    const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let (y, m, day) = (d.year(), d.month(), d.day());
    let (_, jm, jd) = crate::render::to_jalali(y.into(), m.into(), day.into());
    let week = d.weekday().num_days_from_monday() as usize;
    let month = usize::try_from(jm - 1).ok()?;
    Some(match lang {
        Lang::Ar => format!("{} {jd} {}", AR[week], karb_core::jalali::MONTHS[month]),
        Lang::Pt => format!("{} {jd} {}", PT[week], MONTHS[month]),
        _ => format!("{} {jd} {}", EN[week], MONTHS[month]),
    })
}
