//! `/licenses/compare` (ADR 0026; stage 2 of #426): two or three licences
//! side by side. What they share is left out; the last row lists only the
//! requirements each one has apart from the others. The picks are in the
//! address (`?ids=a,b,c`, as on rah-andaz, or one `c.<id>=1` per ticked box
//! of the finder's form), so the page works without any script.

use crate::facts;
use karb_core::sdk::{PageError, PageFuture, PageInput, Read, Value, json, sqlx};
use std::collections::BTreeSet;

/// The most licences one comparison holds.
pub const MAX_COMPARE: usize = 3;

fn failed(e: sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

fn plain(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The licence ids asked for, each once, at most [`MAX_COMPARE`]: first those
/// of `?ids=` in the order written, then the finder's ticked boxes
/// (`c.<place in the list>=<id>`) from the top of the list down. The second
/// value says that more than that were picked.
fn picks(input: &PageInput) -> (Vec<String>, bool) {
    let listed = input
        .query
        .get("ids")
        .into_iter()
        .flat_map(|v| v.split(',').map(str::trim));
    let mut ticked: Vec<(u32, &str)> = input
        .query
        .iter()
        .filter_map(|(k, v)| Some((k.strip_prefix("c.")?.parse().ok()?, v.as_str())))
        .collect();
    ticked.sort_unstable();
    let mut out: Vec<String> = vec![];
    for id in listed.chain(ticked.into_iter().map(|(_, id)| id)) {
        if plain(id) && !out.iter().any(|o| o == id) {
            out.push(id.to_owned());
        }
    }
    let more = out.len() > MAX_COMPARE;
    out.truncate(MAX_COMPARE);
    (out, more)
}

const KINDS: [(&str, &str); 3] = [
    ("inquiry", "استعلام"),
    ("condition", "شرط"),
    ("document", "مدرک"),
];

struct Column {
    head: Value,
    /// `(kind, label, mode)` of every item, in the order stored.
    items: Vec<(String, String, Option<String>)>,
}

type LicenceRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The comparison. Unknown ids are skipped; with fewer than two licences
/// the page says how to pick them (`enough` is false).
pub fn compare_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let mut columns = vec![];
        let (ids, more) = picks(&input);
        for id in ids {
            let row: Option<LicenceRow> = sqlx::query_as(
                "SELECT l.id, l.title, l.issuer, l.issue_duration, l.validity, m.receiver_types
                 FROM licenses_license l
                 LEFT JOIN licenses_license_meta m ON m.license_id = l.id
                 WHERE l.id = ?",
            )
            .bind(&id)
            .fetch_optional(read.conn())
            .await
            .map_err(failed)?;
            let Some((id, title, issuer, duration, validity, receivers)) = row else {
                continue;
            };
            let items: Vec<(String, String, Option<String>)> = sqlx::query_as(
                "SELECT i.kind, i.label, im.mode
                 FROM licenses_item i
                 LEFT JOIN licenses_item_meta im
                   ON im.license_id = i.license_id AND im.kind = i.kind AND im.seq = i.seq
                 WHERE i.license_id = ? ORDER BY i.kind, i.seq",
            )
            .bind(&id)
            .fetch_all(read.conn())
            .await
            .map_err(failed)?;
            let counts = facts::counts(
                items
                    .iter()
                    .map(|(kind, label, mode)| (kind.as_str(), label.as_str(), mode.as_deref())),
            );
            let text = |v: Option<String>| v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
            columns.push(Column {
                head: json!({
                    "id": id, "title": title, "issuer": text(issuer),
                    "days": facts::issue_working_days(duration.as_deref()),
                    "validity": text(validity), "receivers": text(receivers),
                    "requirements": counts.requirements,
                    "offline_checks": counts.offline_checks,
                }),
                items,
            });
        }
        let keys: Vec<BTreeSet<(&str, &str)>> = columns
            .iter()
            .map(|c| {
                c.items
                    .iter()
                    .map(|(kind, label, _)| (kind.as_str(), label.trim()))
                    .collect()
            })
            .collect();
        let mut out = vec![];
        for (i, c) in columns.iter().enumerate() {
            let mut seen = BTreeSet::new();
            let mut only_here = vec![];
            for (kind, label, mode) in &c.items {
                let Some((_, kind_name)) = KINDS.iter().find(|k| k.0 == kind) else {
                    continue;
                };
                let label = label.trim();
                if (kind == "condition" && facts::is_rule_like(label))
                    || !seen.insert((kind.as_str(), label))
                    || keys
                        .iter()
                        .enumerate()
                        .any(|(j, s)| j != i && s.contains(&(kind.as_str(), label)))
                {
                    continue;
                }
                only_here.push(json!({"kind": kind, "kind_name": kind_name, "label": label,
                                      "offline": facts::is_offline(mode.as_deref())}));
            }
            let mut column = c.head.clone();
            column["only_here"] = Value::Array(only_here);
            out.push(column);
        }
        Ok(json!({"enough": out.len() >= 2, "columns": out, "max": MAX_COMPARE, "more": more}))
    })
}
