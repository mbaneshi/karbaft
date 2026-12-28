//! `GET /v1/analytics?days=7|30|90`: views per day, top pages, top referrers.

use super::bazdid::{Answer, Numbers, db, refused};
use chrono::Duration;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Params {
    days: Option<u32>,
}

#[derive(Serialize, PartialEq, Debug)]
pub struct DayViews {
    day: String,
    views: i64,
}

#[derive(Serialize)]
pub struct PageViews {
    path: String,
    views: i64,
}

#[derive(Serialize)]
pub struct ReferrerViews {
    host: String,
    views: i64,
}

#[derive(Serialize)]
pub struct Report {
    days: u32,
    total: i64,
    /// One entry per day of the window, oldest first, zero-filled.
    per_day: Vec<DayViews>,
    top_pages: Vec<PageViews>,
    /// Direct visits (empty referrer) are not listed.
    top_referrers: Vec<ReferrerViews>,
    /// Views lost since start-up because the buffer was full.
    dropped: u64,
}

const TOP: i64 = 10;

impl Numbers {
    pub async fn views(self, p: Params) -> Answer<Report> {
        let days = p.days.unwrap_or(30);
        if ![7, 30, 90].contains(&days) {
            return Err(refused("/days", "enum", "days must be 7, 30 or 90"));
        }
        // Make recent views visible without waiting for the 60 s tick.
        let _ = self.analytics.flush(&self.pool).await;

        let now = self.now;
        let first = self
            .bazdid
            .day_of(now - Duration::days(i64::from(days) - 1));

        let rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT day, SUM(views) FROM pageview_daily WHERE day >= ? GROUP BY day",
        )
        .bind(&first)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let per_day: Vec<DayViews> = (0..i64::from(days))
            .rev()
            .map(|back| {
                let day = self.bazdid.day_of(now - Duration::days(back));
                let views = rows.iter().find(|(d, _)| *d == day).map_or(0, |r| r.1);
                DayViews { day, views }
            })
            .collect();
        let total = per_day.iter().map(|d| d.views).sum();

        let top_pages: Vec<(String, i64)> = sqlx::query_as(
            "SELECT path, SUM(views) AS v FROM pageview_daily WHERE day >= ? \
         GROUP BY path ORDER BY v DESC, path LIMIT ?",
        )
        .bind(&first)
        .bind(TOP)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let top_referrers: Vec<(String, i64)> = sqlx::query_as(
            "SELECT referrer_host, SUM(views) AS v FROM pageview_daily \
         WHERE day >= ? AND referrer_host <> '' \
         GROUP BY referrer_host ORDER BY v DESC, referrer_host LIMIT ?",
        )
        .bind(&first)
        .bind(TOP)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        Ok(Report {
            days,
            total,
            per_day,
            top_pages: top_pages
                .into_iter()
                .map(|(path, views)| PageViews { path, views })
                .collect(),
            top_referrers: top_referrers
                .into_iter()
                .map(|(host, views)| ReferrerViews { host, views })
                .collect(),
            dropped: self.analytics.dropped(),
        })
    }
}
