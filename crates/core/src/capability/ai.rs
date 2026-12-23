//! The `ai` capability: chat completion with tool calls. Every request goes
//! through `AiSender::complete`, which redacts personal data first.

use super::redact::Redactor;
use super::sms::CapabilityError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// The raw string the model sent; it may not be JSON.
    pub arguments: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Picture>,
}

/// A picture beside a message's text. History keeps `file`; the bytes are
/// loaded for the call that sends them and are never stored.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub file: String,
    #[serde(skip)]
    pub content_type: String,
    /// Empty once stored: such a picture is not sent again.
    #[serde(skip)]
    pub bytes: Vec<u8>,
}

/// Never the bytes.
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({}, {} bytes)", self.file, self.bytes.len())
    }
}

impl Picture {
    /// The `data:` URL a provider sends; `None` when nothing is loaded.
    pub fn data_url(&self) -> Option<String> {
        use base64::Engine as _;
        (!self.bytes.is_empty()).then(|| {
            let data = base64::engine::general_purpose::STANDARD.encode(&self.bytes);
            format!("data:{};base64,{data}", self.content_type)
        })
    }
}

impl Message {
    fn new(role: Role, text: &str) -> Message {
        Message {
            role,
            content: text.to_owned(),
            tool_calls: Vec::new(),
            tool_call_id: None,
            pictures: Vec::new(),
        }
    }
    pub fn system(text: &str) -> Message {
        Message::new(Role::System, text)
    }
    pub fn user(text: &str) -> Message {
        Message::new(Role::User, text)
    }
    pub fn assistant(text: &str) -> Message {
        Message::new(Role::Assistant, text)
    }
    pub fn tool(call_id: &str, text: &str) -> Message {
        Message {
            tool_call_id: Some(call_id.to_owned()),
            ..Message::new(Role::Tool, text)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiRequest {
    pub messages: Vec<Message>,
    pub tools: Vec<ToolSpec>,
    /// Structured output, passed through as given
    /// (`{"type":"json_schema", ...}`); omitted from the request when `None`.
    #[serde(default)]
    pub response_format: Option<Value>,
}

/// What one completion cost, as the provider reported it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiUsage {
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    /// The provider's own cost estimate in rials, when it sends one
    /// (AvalAI reports toman; the provider converts, x10).
    pub cost_rial: Option<i64>,
    /// The model that answered, as the provider named it.
    pub model: String,
    /// The provider id that answered; filled in by `AiSender`.
    #[serde(default)]
    pub provider: String,
    /// Prompt tokens served from the provider's cache (0 when not reported).
    #[serde(default)]
    pub cached_tokens: i64,
    /// Hidden reasoning tokens (0 when not reported).
    #[serde(default)]
    pub reasoning_tokens: i64,
    /// The provider's request id, for support and cost reconciliation.
    #[serde(default)]
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    /// `None` when the provider reported no usage (e.g. `FakeAi` by default).
    #[serde(default)]
    pub usage: Option<AiUsage>,
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    /// "fake", "avalai", "local".
    fn id(&self) -> &str;
    /// True for a model on the site's own machines: what it is sent never
    /// leaves them. A site set to `local_only` reaches only these.
    fn is_local(&self) -> bool {
        false
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError>;
}

/// A provider answered that the request itself is not acceptable (HTTP
/// 400), carried inside [`CapabilityError::Other`].
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RequestRefused(pub String);

/// Tries providers in order with failover. A chain is sent through only by
/// the gate ([`super::AiGate`]), which is the one door for a model call.
#[derive(Clone)]
pub struct AiSender {
    providers: Vec<Arc<dyn AiProvider>>,
}

impl AiSender {
    pub fn new(providers: Vec<Arc<dyn AiProvider>>) -> AiSender {
        AiSender { providers }
    }

    /// False when no provider is configured (the `ai` capability is missing).
    pub fn has_provider(&self) -> bool {
        !self.providers.is_empty()
    }

    /// The same chain without the providers that are not local.
    pub fn local_only(&self) -> AiSender {
        AiSender::new(
            self.providers
                .iter()
                .filter(|p| p.is_local())
                .cloned()
                .collect(),
        )
    }

    /// Redacts every message `content` and every tool-call `arguments` before
    /// any provider sees them, and restores both in the response.
    /// `Unavailable`, `Quota` and `Auth` fall through to the next provider;
    /// anything else stops. When all fall through, the last error is returned.
    pub(crate) async fn complete(
        &self,
        req: AiRequest,
        r: &mut Redactor,
    ) -> Result<AiResponse, CapabilityError> {
        let mut safe = req;
        for m in &mut safe.messages {
            m.content = r.redact(&m.content);
            for tc in &mut m.tool_calls {
                tc.arguments = r.redact(&tc.arguments);
            }
        }
        let mut last = CapabilityError::Unavailable("no ai provider configured".into());
        for p in &self.providers {
            match p.complete(&safe).await {
                Ok(mut resp) => {
                    if let Some(u) = &mut resp.usage
                        && u.provider.is_empty()
                    {
                        u.provider = p.id().to_owned();
                    }
                    resp.content = r.restore(&resp.content);
                    for tc in &mut resp.tool_calls {
                        tc.arguments = r.restore(&tc.arguments);
                    }
                    return Ok(resp);
                }
                Err(
                    e @ (CapabilityError::Unavailable(_)
                    | CapabilityError::Quota
                    | CapabilityError::Auth),
                ) => last = e,
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }
}

/// Test double: records every request, answers from `script`, then with
/// `AiResponse { content: "باشه.", tool_calls: [] }`.
#[derive(Default)]
pub struct FakeAi {
    pub script: Mutex<VecDeque<Result<AiResponse, CapabilityError>>>,
    pub seen: Mutex<Vec<AiRequest>>,
}

#[async_trait]
impl AiProvider for FakeAi {
    fn id(&self) -> &str {
        "fake"
    }

    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        self.seen.lock().expect("fake ai lock").push(req.clone());
        match self.script.lock().expect("fake ai lock").pop_front() {
            Some(r) => r,
            None => Ok(AiResponse {
                content: "باشه.".into(),
                tool_calls: Vec::new(),
                usage: None,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{Capabilities, contract::ai_suite};

    struct Named(&'static str, fn() -> CapabilityError);
    #[async_trait]
    impl AiProvider for Named {
        fn id(&self) -> &str {
            self.0
        }
        async fn complete(&self, _: &AiRequest) -> Result<AiResponse, CapabilityError> {
            Err((self.1)())
        }
    }

    fn req(text: &str) -> AiRequest {
        AiRequest {
            messages: vec![Message::user(text)],
            ..Default::default()
        }
    }

    fn scripted(rs: Vec<Result<AiResponse, CapabilityError>>) -> Arc<FakeAi> {
        let f = FakeAi::default();
        f.script.lock().unwrap().extend(rs);
        Arc::new(f)
    }

    fn call(name: &str, args: &str) -> AiResponse {
        AiResponse {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "c1".into(),
                name: name.into(),
                arguments: args.into(),
            }],
            usage: None,
        }
    }

    #[tokio::test]
    async fn fake_passes_contract() {
        let f = scripted(vec![
            Ok(AiResponse {
                content: "سلام".into(),
                tool_calls: vec![],
                usage: None,
            }),
            Ok(call("ping", "{\"x\":1}")),
        ]);
        ai_suite(f.as_ref()).await;
        assert_eq!(f.seen.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn sender_redacts_before_provider_and_restores_after() {
        let f = scripted(vec![Ok(call("lookup", "{\"phone\":\"[PHONE_1]\"}"))]);
        let caps = Capabilities::default().with_ai(f.clone());
        let mut r = Redactor::default();
        let resp = caps
            .ai()
            .complete(req("زنگ بزن به 09123456789"), &mut r)
            .await
            .unwrap();
        let seen = f.seen.lock().unwrap();
        assert!(!seen[0].messages[0].content.contains("09123456789"));
        assert!(seen[0].messages[0].content.contains("[PHONE_1]"));
        assert!(resp.tool_calls[0].arguments.contains("09123456789"));
    }

    #[tokio::test]
    async fn sender_redacts_tool_call_arguments_in_history() {
        let f = scripted(vec![]);
        let mut m = Message::assistant("");
        m.tool_calls.push(ToolCall {
            id: "1".into(),
            name: "t".into(),
            arguments: "{\"to\":\"a@b.ir\"}".into(),
        });
        let rq = AiRequest {
            messages: vec![m, Message::tool("1", "ok 09123456789")],
            ..Default::default()
        };
        AiSender::new(vec![f.clone()])
            .complete(rq, &mut Redactor::default())
            .await
            .unwrap();
        let seen = f.seen.lock().unwrap();
        assert_eq!(
            seen[0].messages[0].tool_calls[0].arguments,
            "{\"to\":\"[EMAIL_1]\"}"
        );
        assert_eq!(seen[0].messages[1].content, "ok [PHONE_1]");
    }

    #[tokio::test]
    async fn sender_fails_over_on_unavailable_and_auth() {
        let b = scripted(vec![Ok(AiResponse {
            content: "from b".into(),
            tool_calls: vec![],
            usage: None,
        })]);
        let s = AiSender::new(vec![
            Arc::new(Named("a", || CapabilityError::Auth)),
            Arc::new(Named("a2", || CapabilityError::Unavailable("down".into()))),
            b,
        ]);
        let r = s
            .complete(req("hi"), &mut Redactor::default())
            .await
            .unwrap();
        assert_eq!(r.content, "from b");

        let s = AiSender::new(vec![
            Arc::new(Named("a", || CapabilityError::Auth)),
            Arc::new(Named("b", || CapabilityError::Unavailable("down".into()))),
        ]);
        let r = s.complete(req("hi"), &mut Redactor::default()).await;
        assert!(matches!(r, Err(CapabilityError::Unavailable(_))));
    }

    #[tokio::test]
    async fn sender_stops_on_other() {
        let b = scripted(vec![]);
        let s = AiSender::new(vec![
            Arc::new(Named("a", || {
                CapabilityError::Other(anyhow::anyhow!("bad request"))
            })),
            b.clone(),
        ]);
        let r = s.complete(req("hi"), &mut Redactor::default()).await;
        assert!(matches!(r, Err(CapabilityError::Other(_))));
        assert!(b.seen.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn no_provider_is_unavailable() {
        let r = Capabilities::default()
            .ai()
            .complete(req("hi"), &mut Redactor::default())
            .await;
        assert!(matches!(r, Err(CapabilityError::Unavailable(_))));
    }

    #[test]
    fn capabilities_has_ai_only_with_provider() {
        let caps = Capabilities::new(["ai"]);
        assert!(!caps.has("ai"));
        let caps = caps.with_ai(Arc::new(FakeAi::default()));
        assert!(caps.has("ai"));
        assert!(format!("{caps:?}").contains("\"fake\""));
    }
}
