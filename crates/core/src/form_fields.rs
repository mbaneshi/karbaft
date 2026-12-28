//! The list of fields a form draws (`fields`, #670). An area of its own,
//! naming no other: the page check asks it.

use serde_json::Value;

/// What is wrong with the `fields` of a form's props, as `(pointer, code)`:
/// the name and the phone are in the list, nothing is listed twice, and only a
/// form that always asks for consent (`asks_consent`) has a list.
pub(crate) fn errors(props: &Value, asks_consent: bool) -> Vec<(String, String)> {
    let mut out = vec![];
    let Some(list) = props["fields"].as_array().filter(|l| !l.is_empty()) else {
        return out;
    };
    let listed: Vec<_> = list.iter().filter_map(|f| f["field"].as_str()).collect();
    if !["name", "phone"].iter().all(|f| listed.contains(f)) {
        out.push(("/fields".to_owned(), "form.fields_missing".to_owned()));
    }
    for (i, f) in listed.iter().enumerate() {
        if listed[..i].contains(f) {
            let at = format!("/fields/{i}/field");
            out.push((at, "form.fields_twice".to_owned()));
        }
    }
    if !asks_consent {
        out.push(("/fields".to_owned(), "form.fields_variant".to_owned()));
    }
    out
}
