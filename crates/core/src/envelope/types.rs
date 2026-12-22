//! The envelope's words and its row.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// An enum stored as one lowercase word; its variants are declared from the
/// lowest rank to the highest.
macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($variant),+ }
        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $word),+ }
            }
            pub fn parse(s: &str) -> anyhow::Result<Self> {
                match s {
                    $($word => Ok(Self::$variant),)+
                    other => anyhow::bail!("unknown {}: {other:?}", stringify!($name)),
                }
            }
            /// Its place in the declared order.
            pub fn rank(self) -> u8 {
                self as u8
            }
        }
    };
}

words!(Direction { In = "in", Out = "out" });

words!(
    /// How far the origin is trusted. Set by the door from the channel and
    /// the type, never by the caller.
    Trust { External = "external", Agent = "agent", Verified = "verified", Internal = "internal" }
);

impl Trust {
    /// Whether content at this trust may itself authorize an action.
    pub fn authorizes(self) -> bool {
        matches!(self, Trust::Verified | Trust::Internal)
    }
}

words!(
    /// How private the content is. `Personal` and stricter never go to an
    /// online model.
    Sensitivity {
        Public = "public",
        Business = "business",
        Personal = "personal",
        Financial = "financial",
        Location = "location",
        Medical = "medical",
    }
);

words!(
    /// Who may see it, from the widest to the most private.
    Visibility { Public = "public", Staff = "staff", Owner = "owner" }
);

words!(State {
    Received = "received",
    Quarantined = "quarantined",
    Admitted = "admitted",
    Understood = "understood",
    Proposed = "proposed",
    Approved = "approved",
    Delivered = "delivered",
    Failed = "failed",
    Expired = "expired",
    Tombstoned = "tombstoned",
});

words!(PayloadKind { Inline = "inline", Blob = "blob", Stream = "stream" });

words!(PrincipalKind {
    Person = "person",
    Channel = "channel",
    AgentRun = "agent_run",
    System = "system",
});

words!(Relation {
    DerivedFrom = "derived_from",
    ReplyTo = "reply_to",
    EvidenceFor = "evidence_for",
});

words!(ArtifactKind {
    Text = "text",
    Transcript = "transcript",
    Ocr = "ocr",
    Caption = "caption",
    Fields = "fields",
    Summary = "summary",
});

words!(ArtifactStatus {
    Proposed = "proposed",
    Accepted = "accepted",
    Rejected = "rejected",
    Superseded = "superseded",
});

/// One envelope, as stored. Personal data: `inline` and `subject`.
#[derive(Debug, Clone, PartialEq)]
pub struct Envelope {
    pub id: String,
    pub direction: Direction,
    pub type_: String,
    pub type_version: u32,
    pub source: String,
    pub dedupe_key: Option<String>,
    pub principal_kind: PrincipalKind,
    pub principal_id: String,
    pub occurred_at: DateTime<Utc>,
    pub received_at: DateTime<Utc>,
    pub subject: Option<String>,
    pub trust: Trust,
    pub sensitivity: Sensitivity,
    pub retention_until: Option<DateTime<Utc>>,
    pub visibility: Visibility,
    pub consent_ref: Option<String>,
    pub licence: Option<String>,
    pub payload_kind: PayloadKind,
    pub inline: Option<Value>,
    pub blob_id: Option<String>,
    pub content_hash: Option<String>,
    pub mime: Option<String>,
    pub size: Option<i64>,
    pub caused_by: Option<String>,
    pub run_id: Option<String>,
    /// For an outbound envelope this is its outbox row's delivery state.
    pub state: State,
}

/// What a processor derived from an envelope. Personal data: `content`.
#[derive(Debug, Clone, PartialEq)]
pub struct Artifact {
    pub id: String,
    pub envelope_id: String,
    pub kind: ArtifactKind,
    pub processor: String,
    pub processor_version: String,
    pub model: Option<String>,
    pub language: Option<String>,
    pub confidence: f64,
    pub content: Option<Value>,
    pub content_hash: String,
    pub sensitivity: Sensitivity,
    pub retention_until: Option<DateTime<Utc>>,
    pub status: ArtifactStatus,
}
