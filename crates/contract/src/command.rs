//! Commands: every action on a site is one, called by name with a JSON input.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `GET`: the commands the caller may run, as [`CommandInfo`]s.
pub const COMMANDS: &str = "/v1/commands";
/// `GET`: the same commands as function tools for a model ([`Tools`]).
pub const AGENT_TOOLS: &str = "/v1/agent/tools";

/// `POST` path that runs a command. The body is the command's input; the
/// answer is the command's own JSON, or a [`crate::Problem`].
pub fn run_path(name: &str) -> String {
    format!("{COMMANDS}/{name}")
}

/// The header of the second [`run_path`] request: the `confirm` that the
/// answer `command.confirmation_needed` gave.
pub const CONFIRM_HEADER: &str = "x-karb-confirm";

/// What a command does beyond the site's own records. A person confirms
/// every one but `Inside`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    Inside,
    Outward,
    Money,
    Erases,
    /// A value this build does not know: a newer site's. It asks too.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

/// What stops a command from happening twice for one press.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OnceBy {
    /// The input field that carries the version the person saw.
    Version(String),
    /// The input field that carries a key the window makes when it opens.
    Key(String),
    /// The site's own state; nothing to send. A sentence for developers.
    State(String),
    /// A kind this build does not know: a newer site's.
    #[serde(untagged)]
    #[schemars(skip)]
    Unknown(Value),
}

/// What an agent may do with a command. A person holding the permission
/// always runs it directly; a visitor runs only `Auto` commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Autonomy {
    /// The agent runs it.
    Auto,
    /// The agent's call becomes a proposal a person decides.
    Ask,
    /// Never offered to an agent.
    Never,
    /// A value this build does not know: a newer site's. Treat it as `Never`.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

/// One command, as the site describes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CommandInfo {
    pub name: String,
    pub description: String,
    /// The permission a caller must hold, e.g. `lead:update`.
    pub permission: String,
    pub autonomy: Autonomy,
    /// Whether a visitor of the public site may run it.
    pub visitor: bool,
    /// Not said yet: absent or null, and nobody is asked.
    #[serde(default)]
    pub effect: Option<Effect>,
    /// With `outward` and `money`.
    #[serde(default)]
    pub once: Option<OnceBy>,
    /// JSON Schema of the input.
    pub input_schema: Value,
}

/// The answer of [`AGENT_TOOLS`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Tools {
    pub tools: Vec<Tool>,
}

/// A command in the function-tool form models take.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Tool {
    /// Always `function`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub kind: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ToolFunction {
    /// The command's name in the form a model accepts.
    pub name: String,
    pub description: String,
    /// JSON Schema of the arguments.
    pub parameters: Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autonomy_is_lowercase_on_the_wire() {
        assert_eq!(serde_json::to_string(&Autonomy::Ask).unwrap(), r#""ask""#);
        assert_eq!(run_path("lead.update"), "/v1/commands/lead.update");
        let newer: Autonomy = serde_json::from_str(r#""sometimes""#).unwrap();
        assert_eq!(newer, Autonomy::Unknown);
        let newer: OnceBy = serde_json::from_str(r#"{"moon": "full"}"#).unwrap();
        assert!(matches!(newer, OnceBy::Unknown(_)));
        let known: OnceBy = serde_json::from_str(r#"{"key": "request_id"}"#).unwrap();
        assert_eq!(known, OnceBy::Key("request_id".into()));
    }
}
