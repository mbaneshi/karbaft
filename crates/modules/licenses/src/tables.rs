//! The catalogue's tables as the kernel declares them, so that the import and
//! `licenses.derive` write them through side calls. `SETUP` in `lib.rs` still
//! makes them, with its defaults and indexes: a site made by this version can
//! go back to one that writes them itself.

use karb_core::sdk::{Column, SideTable};

/// An item's kinds, as `licenses.import` accepts them.
const KIND: Column = Column::Word(&["condition", "document", "inquiry", "cost"]);

/// Text of the published catalogue, or worked out of it.
const TEXT: Column = Column::Machine {
    max: usize::MAX,
    made_by: "the published licence catalogue, and what the import and derive make of it",
};

const ITEMS_END: &str = "replaced by the next import of its licence";

pub(crate) fn license() -> SideTable {
    SideTable::new("licenses_license")
        .key("id", TEXT)
        .optional("code", TEXT)
        .required("title", TEXT)
        .optional("official_title", TEXT)
        .optional("issuer", TEXT)
        .required("sector", TEXT)
        .optional("introduction", TEXT)
        .optional("guide", TEXT)
        .optional("receive_method", TEXT)
        .optional("issue_duration", TEXT)
        .optional("validity", TEXT)
        .required("source_url", TEXT)
        .required("retrieved_at", TEXT)
        .kept_for_ever("written over by the next import; no import removes a licence")
}

pub(crate) fn item() -> SideTable {
    SideTable::new("licenses_item")
        .key("license_id", TEXT)
        .key("kind", KIND)
        .key("seq", Column::Number)
        .required("label", TEXT)
        .optional("description", TEXT)
        .optional("amount", TEXT)
        .kept_for_ever(ITEMS_END)
}

pub(crate) fn item_meta() -> SideTable {
    SideTable::new("licenses_item_meta")
        .key("license_id", TEXT)
        .key("kind", KIND)
        .key("seq", Column::Number)
        .optional("gateway", TEXT)
        .optional("mode", TEXT)
        .optional("answered_by", TEXT)
        .kept_for_ever(ITEMS_END)
}

pub(crate) fn license_meta() -> SideTable {
    SideTable::new("licenses_license_meta")
        .key("license_id", TEXT)
        .optional("receiver_types", TEXT)
        .required("for_person", Column::Flag)
        .required("for_company", Column::Flag)
        .required("for_foreign", Column::Flag)
        .optional("family_id", TEXT)
        .kept_for_ever(ITEMS_END)
}

/// What the finder on `/licenses` searches (title, tags and issuer, folded) and
/// filters and orders by.
pub(crate) fn finder() -> SideTable {
    SideTable::new("licenses_finder")
        .key("license_id", TEXT)
        .required("title_n", TEXT)
        .required("tags_n", TEXT)
        .required("issuer_n", TEXT)
        .required("requirement_count", Column::Number)
        .required("offline_check_count", Column::Number)
        .optional("issue_working_days", Column::Number)
        .kept_for_ever(ITEMS_END)
}

pub(crate) fn sector() -> SideTable {
    SideTable::new("licenses_sector")
        .key("slug", TEXT)
        .required("name", TEXT)
        .kept_for_ever("renamed by a later import; none removes a sector")
}

pub(crate) fn check() -> SideTable {
    SideTable::new("licenses_check")
        .key("label", TEXT)
        .optional("answered_by", TEXT)
        .required("offline", Column::Flag)
        .required("license_count", Column::Number)
        .required("is_base_kit", Column::Flag)
        .kept_for_ever("worked out anew by derive, which removes what is gone")
}

pub(crate) fn family() -> SideTable {
    SideTable::new("licenses_family")
        .key("id", TEXT)
        .required("size", Column::Number)
        .required("sample_title", TEXT)
        .kept_for_ever("worked out anew by derive, which removes what is gone")
}
