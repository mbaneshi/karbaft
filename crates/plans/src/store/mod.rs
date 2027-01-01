//! Every statement of the plans' three tables (F, 1 January 2027), moved as it
//! stood. The payment intent is the kernel's: it is read here, never written.

mod catalogue;
mod money;
mod read;

pub use catalogue::SavePlan;
pub use money::{PlanGrants, RefundInput, RefundPurchase, checkout, grant_tx};
pub use read::{
    active_plan, einvoice_pending, entitlements_for, list_plans, purchase, purchase_for_intent,
    purchases, purchases_for,
};

fn db(e: sqlx::Error) -> karb_core::command::CommandError {
    karb_core::command::CommandError::Other(e.into())
}
