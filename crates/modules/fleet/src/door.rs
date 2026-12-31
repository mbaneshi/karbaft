//! `GET /demo/{trade}`: the public door to a demo.
//!
//! It sends a visitor on only while the row is listed, its address is one of
//! our own hosts (tested again here), the site is nobody's prospect and a
//! check of that address, no older than half an hour, found it ready. A listed
//! demo that is not ready gets a page in this site's frame that says so, with
//! its still picture and a link to the home page, where the request form is.
//! Everything else is 404.

use crate::CHECK_EVERY_SECS;
use crate::demo::{Demo, DemoRow, own_host};
use crate::settings::ControlRoomSettings;
use crate::sql::prospect::made_for_a_prospect;
use karb_core::sdk::{
    Address, Answer, CommandError, Entity, Find, Read, Refuse, Request, Who, async_trait, json,
};

/// A passed check older than this opens no door.
const STALE_AFTER_SECS: i64 = 3 * CHECK_EVERY_SECS;

fn trade_shape_ok(trade: &str) -> bool {
    (1..=40).contains(&trade.len()) && trade.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

/// The demo of one trade; a row that does not parse is none.
async fn demo_of(read: &mut Read, trade: &str) -> Result<Option<DemoRow>, CommandError> {
    let by_trade = Find::all().eq("trade", trade);
    let rows = read.records().find(Demo::TYPE, &by_trade).await?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    let (Some(id), Some(version)) = (row["id"].as_str(), row["version"].as_i64()) else {
        return Ok(None);
    };
    let id = id.to_owned();
    let data = serde_json::from_value::<Demo>(row["data"].clone());
    Ok(data.ok().map(|data| DemoRow::new(id, version, data)))
}

/// The listed demo of a trade and the host it may send a visitor to. Without
/// the room's parts there is no zone, so no host is ours.
async fn listed(
    read: &mut Read,
    trade: &str,
    room: bool,
) -> Result<Option<(DemoRow, String)>, CommandError> {
    let row = demo_of(read, trade).await?;
    let Some(row) = row.filter(|r| r.data.listed && room) else {
        return Ok(None);
    };
    let settings: ControlRoomSettings = read.settings().await?;
    let zone = settings.provision_zone.unwrap_or_default();
    let Some(host) = own_host(&row.data.address, &zone).map(str::to_owned) else {
        return Ok(None);
    };
    Ok((!made_for_a_prospect(read, &host).await?).then_some((row, host)))
}

pub(crate) struct Door {
    /// Whether this site has the room's parts, and so its settings.
    pub(crate) room: bool,
}

#[async_trait]
impl Address for Door {
    fn path(&self) -> &'static str {
        "/demo/{trade}"
    }

    fn who(&self) -> Who {
        Who::Anyone
    }

    fn private(&self) -> bool {
        true
    }

    fn leaves_site(&self) -> bool {
        true
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let trade = req.param("trade");
        if !trade_shape_ok(trade) {
            return Err(Refuse::NotFound);
        }
        let mut read = req.read().await?;
        let found = listed(&mut read, trade, self.room).await?;
        drop(read);
        let Some((row, host)) = found else {
            return Err(Refuse::NotFound);
        };
        let now = req.now();
        let ready = row.current_check().is_some_and(|c| {
            c.up && chrono::DateTime::parse_from_rfc3339(&c.checked_at)
                .is_ok_and(|at| (now - at.to_utc()).num_seconds() <= STALE_AFTER_SECS)
        });
        if ready {
            // Built from the validated host: nothing from the request is in it.
            return Ok(Answer::Leave(format!("https://{host}/")));
        }
        Ok(Answer::Page {
            status: 200,
            template: "demo_down.html",
            data: json!({"title": row.data.title, "still": row.data.still}),
            path: "",
        })
    }
}
