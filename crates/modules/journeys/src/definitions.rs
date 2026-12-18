//! Journey definitions as data. The licences one follows rah-andaz: checks,
//! documents, conditions, costs. The base-kit and rules stages join when the
//! import carries their data (licences import v2).

use crate::model::{Definition, StageDef};

pub const OTHER_STAGE: StageDef = StageDef {
    id: "other",
    title: "سایر",
    kinds: &[],
};

pub const LICENSES: Definition = Definition {
    stages: &[
        StageDef {
            id: "checks",
            title: "استعلام‌ها",
            kinds: &["inquiry"],
        },
        StageDef {
            id: "documents",
            title: "مدارک",
            kinds: &["document"],
        },
        StageDef {
            id: "conditions",
            title: "شرایط",
            kinds: &["condition"],
        },
        StageDef {
            id: "costs",
            title: "هزینه‌ها",
            kinds: &["cost"],
        },
    ],
    audience: &[],
};
