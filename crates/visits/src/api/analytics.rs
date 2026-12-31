//! `GET /v1/analytics?days=7|30|90`: views per day, top pages, top referrers.

use super::bazdid::{Answer, Numbers, refused};
use crate::store::reports::Reports;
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

        let rows = Reports(&self.pool).views_per_day(&first).await?;
        let per_day: Vec<DayViews> = (0..i64::from(days))
            .rev()
            .map(|back| {
                let day = self.bazdid.day_of(now - Duration::days(back));
                let views = rows.iter().find(|(d, _)| *d == day).map_or(0, |r| r.1);
                DayViews { day, views }
            })
            .collect();
        let total = per_day.iter().map(|d| d.views).sum();

        let top_pages = Reports(&self.pool).top_pages(&first, TOP).await?;
        let top_referrers = Reports(&self.pool).top_referrers(&first, TOP).await?;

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
