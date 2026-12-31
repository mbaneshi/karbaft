//! The declaration of a record that belongs to a signed-in customer. What
//! follows from it is `crate::customer_records`, and what may be declared is
//! checked at the start by `customer_checks.rs`.

/// What becomes of a record when its customer's account goes.
#[derive(Debug, Clone, Copy)]
pub enum Customer {
    /// `field` holds the account's id and the record goes with the account;
    /// `gives` are the fields the account's export shows. The generated
    /// commands do not write `field`: the module's own command does.
    GoesWith {
        field: &'static str,
        gives: &'static [&'static str],
    },
}
