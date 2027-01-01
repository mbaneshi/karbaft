//! Every write of the money book: `charges_line`, `charges_expense` and
//! `charges_run`. The commands check; these four functions write. A line is
//! only added or taken back with its opposite, never changed, except that a
//! person's name is blanked. A guard in the kernel's tests holds this file.

use crate::ledger::{BLANKED, Party, now};
use crate::other;
use crate::run::Item;
use karb_core::sdk::{CommandError, Ctx, Tx, anyhow, sqlx};

/// One new line or expense.
pub(crate) enum Entry<'a> {
    Charge {
        party: &'a Party,
        lease: &'a str,
        month: &'a str,
        rial: i64,
        title: &'a str,
        request_id: &'a str,
    },
    Payment {
        party: &'a Party,
        lease: &'a str,
        month: &'a str,
        rial: i64,
        method: &'a str,
        paid_on: &'a str,
        tracking: &'a str,
        request_id: &'a str,
    },
    Expense {
        building: &'a str,
        month: &'a str,
        category: &'a str,
        title: &'a str,
        rial: i64,
        spent_on: &'a str,
        request_id: &'a str,
    },
}

/// A line or an expense to take back, as it was read; `rial` is its own.
pub(crate) enum Back<'a> {
    Line {
        line: i64,
        unit: &'a str,
        lease: &'a str,
        tenant: &'a str,
        month: &'a str,
        rial: i64,
        reason: &'a str,
    },
    Expense {
        expense: i64,
        building: &'a str,
        month: &'a str,
        category: &'a str,
        spent_on: &'a str,
        rial: i64,
        reason: &'a str,
    },
}

/// A building's month, as it is posted.
pub(crate) struct Recorded<'a> {
    pub building: &'a str,
    pub month: &'a str,
    pub request_id: &'a str,
    pub items: &'a [Item],
}

/// Adds one line or expense and gives its number.
pub(crate) async fn write(tx: &mut Tx, ctx: &Ctx, entry: Entry<'_>) -> Result<i64, CommandError> {
    let done =
        match entry {
            // Why direct (`charges_line`, a charge): the number is taken back and used, and
            // `append` does not give it back (the caller gets it, a reversal names it); and the
            // title is a person's words.
            Entry::Charge {
                party,
                lease,
                month,
                rial,
                title,
                request_id,
            } => sqlx::query(
                "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, by_user, at, building_id, request_id)
             VALUES ('charge', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&party.unit)
            .bind(lease)
            .bind(&party.tenant)
            .bind(month)
            .bind(rial)
            .bind(title)
            .bind(&ctx.actor.username)
            .bind(now(ctx))
            .bind(&party.building)
            .bind(request_id)
            .execute(tx.conn())
            .await,
            // Why direct (`charges_line`, a payment): the number is taken back and used, and
            // `append` does not give it back; and the tracking number is typed by a person.
            Entry::Payment {
                party,
                lease,
                month,
                rial,
                method,
                paid_on,
                tracking,
                request_id,
            } => sqlx::query(
                "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, method, paid_on, tracking, request_id, by_user, at, building_id)
             VALUES ('payment', ?, ?, ?, ?, ?, 'پرداخت', ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&party.unit)
            .bind(lease)
            .bind(&party.tenant)
            .bind(month)
            .bind(-rial)
            .bind(method)
            .bind(paid_on)
            .bind(tracking)
            .bind(request_id)
            .bind(&ctx.actor.username)
            .bind(now(ctx))
            .bind(&party.building)
            .execute(tx.conn())
            .await,
            Entry::Expense {
                building,
                month,
                category,
                title,
                rial,
                spent_on,
                request_id,
            } => {
                // Why direct (`charges_expense`): the number is taken back and used, and `append`
                // does not give it back; and the title is a person's words.
                sqlx::query(
                    "INSERT INTO charges_expense (building_id, month, category, title, amount_rial,
                 spent_on, by_user, at, request_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(building)
                .bind(month)
                .bind(category)
                .bind(title)
                .bind(rial)
                .bind(spent_on)
                .bind(&ctx.actor.username)
                .bind(now(ctx))
                .bind(request_id)
                .execute(tx.conn())
                .await
            }
        };
    Ok(done.map_err(other)?.last_insert_rowid())
}

/// Adds the exact opposite of a line or an expense, with the reason.
pub(crate) async fn take_back(tx: &mut Tx, ctx: &Ctx, back: Back<'_>) -> Result<i64, CommandError> {
    let done =
        match back {
            // Why direct (`charges_line`, a reversal): the number is taken back and used, and
            // `append` does not give it back; the reason in the title is a person's words; and the
            // building is read from the reversed line in the same statement.
            Back::Line {
                line,
                unit,
                lease,
                tenant,
                month,
                rial,
                reason,
            } => sqlx::query(
                "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, reverses, by_user, at, building_id)
             VALUES ('reversal', ?, ?, ?, ?, ?, ?, ?, ?, ?,
                     (SELECT building_id FROM charges_line WHERE id = ?))",
            )
            .bind(unit)
            .bind(lease)
            .bind(tenant)
            .bind(month)
            .bind(-rial)
            .bind(reason)
            .bind(line)
            .bind(&ctx.actor.username)
            .bind(now(ctx))
            .bind(line)
            .execute(tx.conn())
            .await,
            Back::Expense {
                expense,
                building,
                month,
                category,
                spent_on,
                rial,
                reason,
            } => {
                // Why direct (`charges_expense`, a reversal): the number is taken back and used,
                // and `append` does not give it back; its title is the reason a person typed.
                sqlx::query(
                    "INSERT INTO charges_expense (building_id, month, category, title, amount_rial,
                 spent_on, reverses, by_user, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(building)
                .bind(month)
                .bind(category)
                .bind(reason)
                .bind(-rial)
                .bind(spent_on)
                .bind(expense)
                .bind(&ctx.actor.username)
                .bind(now(ctx))
                .execute(tx.conn())
                .await
            }
        };
    Ok(done.map_err(other)?.last_insert_rowid())
}

/// Records a month and its lines; gives the run's number and the lines written.
pub(crate) async fn record_month(
    tx: &mut Tx,
    ctx: &Ctx,
    month: Recorded<'_>,
) -> Result<(i64, i64), CommandError> {
    let at = now(ctx);
    // Why direct (`charges_run`, the month's row): the number is taken back and used, and `append`
    // does not give it back (each line of the run carries it); and the book's table holds a
    // person's words (`items` has the units' labels), so it isn't declared.
    let run = sqlx::query(
        "INSERT INTO charges_run (building_id, month, request_id, items, posted_by, posted_at)
             VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(month.building)
    .bind(month.month)
    .bind(month.request_id)
    .bind(serde_json::to_string(month.items).map_err(anyhow::Error::from)?)
    .bind(&ctx.actor.username)
    .bind(&at)
    .execute(tx.conn())
    .await
    .map_err(other)?
    .last_insert_rowid();
    let mut lines = 0;
    for item in month.items {
        let (Some(lease), Some(tenant)) = (&item.lease, &item.tenant) else {
            continue;
        };
        for (kind, title, rial) in [
            ("rent", "اجاره", item.rent_rial),
            ("charge", "شارژ مشترک", item.share_rial),
        ] {
            if rial == 0 {
                continue;
            }
            // Why direct (`charges_line`, a run's line): the book's table holds a person's words,
            // so it isn't declared.
            sqlx::query(
                "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month,
                         amount_rial, title, run_id, by_user, at, building_id)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(kind)
            .bind(&item.unit)
            .bind(lease)
            .bind(tenant)
            .bind(month.month)
            .bind(rial)
            .bind(title)
            .bind(run)
            .bind(&ctx.actor.username)
            .bind(&at)
            .bind(month.building)
            .execute(tx.conn())
            .await
            .map_err(other)?;
            lines += 1;
        }
    }
    Ok((run, lines))
}

/// Blanks what was typed on a tenant's lines; the database allows no other
/// change to a line.
pub(crate) async fn blank_name(tx: &mut Tx, tenant: &str) -> Result<(), CommandError> {
    // Why direct (`charges_line`, blanking a person): the table holds what a person typed, so it
    // can't be declared; and a kernel set writes one value, not one worked out from each row's
    // `kind` and `run_id`.
    sqlx::query(
        "UPDATE charges_line SET tracking = '',
             title = CASE WHEN kind = 'reversal' OR (kind = 'charge' AND run_id IS NULL)
                          THEN ?2 ELSE title END
         WHERE tenant_id = ?1",
    )
    .bind(tenant)
    .bind(BLANKED)
    .execute(tx.conn())
    .await
    .map_err(other)?;
    Ok(())
}
