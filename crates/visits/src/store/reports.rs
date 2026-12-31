//! What the reports read.

use crate::api::bazdid::Answer;
use karb_core::sdk::CommandError;
use sqlx::SqlitePool;

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

const PAGES: &str = "SELECT path, SUM(views) AS v, SUM(visitors), SUM(seconds), SUM(timed), \
     SUM(entries), SUM(exits) FROM visit_daily_page WHERE day BETWEEN ? AND ? \
     GROUP BY path HAVING SUM(views) > 0";

pub(crate) type PageTuple = (String, i64, i64, i64, i64, i64, i64);

const SOURCES: &str = "SELECT host, MAX(kind), SUM(views) AS v, SUM(visitors) \
     FROM visit_daily_source WHERE day BETWEEN ? AND ? GROUP BY host";

const CLICKS: &str = "SELECT path, kind, target, SUM(clicks) AS c FROM visit_daily_click \
     WHERE day BETWEEN ? AND ? GROUP BY path, kind, target";

/// The tables, asked over the pool the server hands in.
pub(crate) struct Reports<'a>(pub(crate) &'a SqlitePool);

impl Reports<'_> {
    /// Rows beyond the limit, from a `COUNT(*)` over the grouped query.
    async fn count(&self, grouped: &str, from: &str, to: &str) -> Answer<i64> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM ({grouped})"
        )))
        .bind(from)
        .bind(to)
        .fetch_one(self.0)
        .await
        .map_err(db)
    }

    pub(crate) async fn count_pages(&self, from: &str, to: &str) -> Answer<i64> {
        self.count(PAGES, from, to).await
    }

    pub(crate) async fn count_sources(&self, from: &str, to: &str) -> Answer<i64> {
        self.count(SOURCES, from, to).await
    }

    pub(crate) async fn count_clicks(&self, from: &str, to: &str) -> Answer<i64> {
        self.count(CLICKS, from, to).await
    }

    /// Views of each day since `from`.
    pub(crate) async fn views_per_day(&self, from: &str) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as("SELECT day, SUM(views) FROM pageview_daily WHERE day >= ? GROUP BY day")
            .bind(from)
            .fetch_all(self.0)
            .await
            .map_err(db)
    }

    /// The most seen paths since `from`.
    pub(crate) async fn top_pages(&self, from: &str, limit: i64) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as(
            "SELECT path, SUM(views) AS v FROM pageview_daily WHERE day >= ? \
         GROUP BY path ORDER BY v DESC, path LIMIT ?",
        )
        .bind(from)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// The hosts most came from since `from`; direct visits are not one.
    pub(crate) async fn top_referrers(&self, from: &str, limit: i64) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as(
            "SELECT referrer_host, SUM(views) AS v FROM pageview_daily \
         WHERE day >= ? AND referrer_host <> '' \
         GROUP BY referrer_host ORDER BY v DESC, referrer_host LIMIT ?",
        )
        .bind(from)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// Views of a range.
    pub(crate) async fn views(&self, from: &str, to: &str) -> Answer<i64> {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(views), 0) FROM pageview_daily WHERE day BETWEEN ? AND ?",
        )
        .bind(from)
        .bind(to)
        .fetch_one(self.0)
        .await
        .map_err(db)
    }

    /// Visitors, sessions and one-page sessions of a range.
    pub(crate) async fn visits(&self, from: &str, to: &str) -> Answer<(i64, i64, i64)> {
        sqlx::query_as(
            "SELECT COALESCE(SUM(visitors), 0), COALESCE(SUM(sessions), 0), \
         COALESCE(SUM(bounces), 0) FROM visit_daily WHERE day BETWEEN ? AND ?",
        )
        .bind(from)
        .bind(to)
        .fetch_one(self.0)
        .await
        .map_err(db)
    }

    /// Visible seconds of a range, and the views that reported them.
    pub(crate) async fn seconds(&self, from: &str, to: &str) -> Answer<(i64, i64)> {
        sqlx::query_as(
            "SELECT COALESCE(SUM(seconds), 0), COALESCE(SUM(timed), 0) \
         FROM visit_daily_page WHERE day BETWEEN ? AND ?",
        )
        .bind(from)
        .bind(to)
        .fetch_one(self.0)
        .await
        .map_err(db)
    }

    /// Views of each day of a range.
    pub(crate) async fn views_by_day(&self, from: &str, to: &str) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as(
            "SELECT day, SUM(views) FROM pageview_daily WHERE day BETWEEN ? AND ? GROUP BY day",
        )
        .bind(from)
        .bind(to)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// Visitors of each day of a range.
    pub(crate) async fn visitors_by_day(&self, from: &str, to: &str) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as("SELECT day, visitors FROM visit_daily WHERE day BETWEEN ? AND ?")
            .bind(from)
            .bind(to)
            .fetch_all(self.0)
            .await
            .map_err(db)
    }

    /// One row for each path.
    pub(crate) async fn pages(&self, from: &str, to: &str, limit: i64) -> Answer<Vec<PageTuple>> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{PAGES} ORDER BY v DESC, path LIMIT ?"
        )))
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// One row for each host.
    pub(crate) async fn sources(
        &self,
        from: &str,
        to: &str,
        limit: i64,
    ) -> Answer<Vec<(String, String, i64, i64)>> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SOURCES} ORDER BY v DESC, host LIMIT ?"
        )))
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// Devices, systems, browsers and screens.
    pub(crate) async fn dims(
        &self,
        from: &str,
        to: &str,
    ) -> Answer<Vec<(String, String, i64, i64)>> {
        sqlx::query_as(
            "SELECT dim, key, SUM(views) AS v, SUM(visitors) FROM visit_daily_dim \
         WHERE day BETWEEN ? AND ? AND dim IN ('device', 'os', 'browser', 'screen') \
         GROUP BY dim, key ORDER BY v DESC, key",
        )
        .bind(from)
        .bind(to)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// One row for each country and province.
    pub(crate) async fn provinces(
        &self,
        from: &str,
        to: &str,
    ) -> Answer<Vec<(String, String, i64, i64)>> {
        sqlx::query_as(
            "SELECT country, province, SUM(views), SUM(visitors) FROM visit_daily_place \
         WHERE day BETWEEN ? AND ? GROUP BY country, province",
        )
        .bind(from)
        .bind(to)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// One row for each city.
    pub(crate) async fn cities(
        &self,
        from: &str,
        to: &str,
    ) -> Answer<Vec<(String, String, String, i64, i64)>> {
        sqlx::query_as(
            "SELECT country, province, city, SUM(views), SUM(visitors) FROM visit_daily_place \
         WHERE day BETWEEN ? AND ? AND city <> '' GROUP BY country, province, city",
        )
        .bind(from)
        .bind(to)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// One row for each thing clicked on a page.
    pub(crate) async fn clicks(
        &self,
        from: &str,
        to: &str,
        limit: i64,
    ) -> Answer<Vec<(String, String, String, i64)>> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{CLICKS} ORDER BY c DESC, path, kind, target LIMIT ?"
        )))
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// Closed sessions of a range, and their seconds.
    pub(crate) async fn sessions(&self, from: &str, to: &str) -> Answer<(i64, i64)> {
        sqlx::query_as(
            "SELECT COALESCE(SUM(sessions), 0), COALESCE(SUM(session_seconds), 0) \
         FROM visit_daily WHERE day BETWEEN ? AND ?",
        )
        .bind(from)
        .bind(to)
        .fetch_one(self.0)
        .await
        .map_err(db)
    }

    /// The first steps of sessions, most taken first.
    pub(crate) async fn flows(
        &self,
        from: &str,
        to: &str,
        limit: i64,
    ) -> Answer<Vec<(String, i64)>> {
        sqlx::query_as(
            "SELECT steps, SUM(sessions) AS n FROM visit_daily_flow WHERE day BETWEEN ? AND ? \
         GROUP BY steps ORDER BY n DESC, steps LIMIT ?",
        )
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(self.0)
        .await
        .map_err(db)
    }

    /// When the newest stored session was last seen, as it is stored.
    pub(crate) async fn last_seen(&self) -> Option<String> {
        sqlx::query_scalar::<_, Option<String>>("SELECT MAX(last_at) FROM visit_session")
            .fetch_one(self.0)
            .await
            .ok()
            .flatten()
    }
}
