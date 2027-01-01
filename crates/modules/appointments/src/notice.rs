//! One sentence in the site's frame, on the booking's own addresses.

use karb_core::sdk::{Answer, Value, json};

pub(crate) const TEMPLATE: &str = "appointments/notice.html";

/// From the words `bk_<name>_t` and `bk_<name>_m`. It says so while the module
/// is off too, and shows nothing of a booking.
pub(crate) fn data(code: &str, name: &str) -> Value {
    json!({"code": code, "name": name, "readable_while_off": true})
}

pub(crate) fn missing(code: &str, name: &str) -> Answer {
    not_there(data(code, name))
}

/// With `closes`, it is "booking is closed" while the module is off.
pub(crate) fn not_there(data: Value) -> Answer {
    Answer::Page {
        status: 404,
        template: TEMPLATE,
        data,
        path: "/b",
    }
}
