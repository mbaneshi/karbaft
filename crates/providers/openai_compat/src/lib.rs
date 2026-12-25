//! OpenAI-compatible chat-completions provider. One implementation serves
//! AvalAI and a local model (llama.cpp, Ollama, vLLM): they differ only in
//! `api_base`, `model` and whether a token is sent.
//!
//! The token is a secret and stays out of every error and `Debug` output.
//! Response bodies are never copied into errors either: a body can echo the
//! prompt, which may hold personal data.

use async_trait::async_trait;
use karb_core::capability::{
    AiProvider, AiRequest, AiResponse, AiUsage, CapabilityError, Message, RequestRefused, Role,
    ToolCall,
};
use serde_json::{Value, json};
use std::time::Duration;

pub struct OpenAiCompat {
    id: String,
    api_base: url::Url,
    token: Option<String>,
    model: String,
    client: reqwest::Client,
    local: bool,
    extra_body: Option<serde_json::Map<String, Value>>,
}

/// Keys of the request body that this provider owns: an extra body may not set them.
const RESERVED_BODY_KEYS: [&str; 5] = ["model", "messages", "tools", "response_format", "stream"];

impl std::fmt::Debug for OpenAiCompat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiCompat")
            .field("id", &self.id)
            .field("api_base", &self.api_base.as_str())
            .field("model", &self.model)
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

impl OpenAiCompat {
    pub fn new(
        id: String,
        api_base: url::Url,
        token: Option<String>,
        model: String,
        timeout: Duration,
    ) -> anyhow::Result<OpenAiCompat> {
        anyhow::ensure!(!id.trim().is_empty(), "ai id is empty");
        anyhow::ensure!(!model.trim().is_empty(), "ai model is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "ai api_base must be an http(s) base url"
        );
        let token = token.filter(|t| !t.trim().is_empty());
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(OpenAiCompat {
            id,
            api_base,
            token,
            model,
            client,
            local: false,
            extra_body: None,
        })
    }

    /// Adds fixed keys to every request body, for a gateway that takes routing or privacy
    /// settings there. OpenRouter's, for example: `{"provider": {"zdr": true,
    /// "data_collection": "deny"}}` keeps a prompt away from providers that retain it. The
    /// keys this provider owns (`model`, `messages`, `tools`, `response_format`, `stream`)
    /// are refused, so an extra body can never change what is asked.
    pub fn extra_body(mut self, extra: Value) -> anyhow::Result<OpenAiCompat> {
        let Value::Object(map) = extra else {
            anyhow::bail!("ai extra body must be a json object");
        };
        if let Some(k) = RESERVED_BODY_KEYS.iter().find(|k| map.contains_key(**k)) {
            anyhow::bail!("ai extra body may not set `{k}`");
        }
        self.extra_body = Some(map).filter(|m| !m.is_empty());
        Ok(self)
    }

    /// Marks the model as running on the site's own machines (`[[ai]]
    /// local = true`): a site set to `local_only` may reach it.
    pub fn local(mut self, local: bool) -> OpenAiCompat {
        self.local = local;
        self
    }

    /// `{api_base}/chat/completions`.
    fn url(&self) -> url::Url {
        let mut u = self.api_base.clone();
        u.path_segments_mut()
            .expect("checked in new")
            .pop_if_empty()
            .push("chat")
            .push("completions");
        u
    }

    fn body(&self, req: &AiRequest) -> Value {
        let mut body = json!({
            "model": self.model,
            "messages": req.messages.iter().map(message_json).collect::<Vec<_>>(),
        });
        if !req.tools.is_empty() {
            body["tools"] = req
                .tools
                .iter()
                .map(|t| {
                    json!({"type": "function", "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    }})
                })
                .collect();
        }
        if let Some(f) = &req.response_format {
            body["response_format"] = f.clone();
        }
        if let Some(extra) = &self.extra_body {
            for (k, v) in extra {
                body[k.as_str()] = v.clone();
            }
        }
        body
    }

    async fn send(&self, req: &AiRequest) -> Result<reqwest::Response, CapabilityError> {
        let mut rb = self.client.post(self.url()).json(&self.body(req));
        if let Some(t) = &self.token {
            rb = rb.bearer_auth(t);
        }
        rb.send().await.map_err(|e| self.transport(e))
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        if e.is_decode() {
            return CapabilityError::Other(anyhow::anyhow!("ai {}: unreadable response", self.id));
        }
        // timeout, connect, reset mid-request: all worth a failover
        let why = if e.is_timeout() {
            "timeout"
        } else if e.is_connect() {
            "connection failed"
        } else {
            "transport error"
        };
        CapabilityError::Unavailable(format!("ai {}: {why}", self.id))
    }
}

/// The AvalAI account balance, as `avalai_credit` reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvalaiCredit {
    /// Toman.
    pub remaining_irt: i64,
    /// Toman per 1 USD.
    pub exchange_rate: f64,
}

impl OpenAiCompat {
    /// `{api_base origin}/user/v1/credit`: for AvalAI's real base URL that
    /// is `https://api.avalai.ir/user/v1/credit`.
    fn credit_url(&self) -> url::Url {
        let mut u = self.api_base.clone();
        u.set_path("/user/v1/credit");
        u.set_query(None);
        u.set_fragment(None);
        u
    }

    /// Reads the account balance from AvalAI's credit endpoint. HTTP
    /// failures map as in `complete`.
    ///
    /// The response shape (top-level `remaining_irt` and `exchange_rate`)
    /// comes from our research notes and has not been checked against the
    /// live API, so each field is read defensively: a JSON number or a
    /// numeric string. A fractional toman balance is rounded down.
    pub async fn avalai_credit(&self) -> Result<AvalaiCredit, CapabilityError> {
        let mut rb = self.client.get(self.credit_url());
        if let Some(t) = &self.token {
            rb = rb.bearer_auth(t);
        }
        let resp = rb.send().await.map_err(|e| self.transport(e))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(map_status(&self.id, status.as_u16()));
        }
        let body: Value = resp.json().await.map_err(|e| self.transport(e))?;
        let field = |k: &str| {
            number(&body[k]).ok_or_else(|| {
                CapabilityError::Other(anyhow::anyhow!(
                    "ai {}: credit response has no numeric `{k}`",
                    self.id
                ))
            })
        };
        let remaining = field("remaining_irt")?;
        let exchange_rate = field("exchange_rate")?;
        if remaining.abs() >= 1e15 {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "ai {}: credit response `remaining_irt` is out of range",
                self.id
            )));
        }
        Ok(AvalaiCredit {
            remaining_irt: remaining.floor() as i64,
            exchange_rate,
        })
    }
}

/// A finite JSON number, or a string holding one.
fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
        .filter(|n| n.is_finite())
}

fn message_json(m: &Message) -> Value {
    let role = match m.role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    };
    let mut v = json!({"role": role, "content": m.content});
    // Loaded pictures go as parts beside the text; a stored one has no
    // bytes and is left out.
    let pictures: Vec<String> = m.pictures.iter().filter_map(|p| p.data_url()).collect();
    if !pictures.is_empty() {
        let mut parts = vec![json!({"type": "text", "text": m.content})];
        parts.extend(
            pictures
                .into_iter()
                .map(|url| json!({"type": "image_url", "image_url": {"url": url}})),
        );
        v["content"] = Value::Array(parts);
    }
    if !m.tool_calls.is_empty() {
        v["tool_calls"] = m
            .tool_calls
            .iter()
            .map(|c| {
                json!({"id": c.id, "type": "function",
                       "function": {"name": c.name, "arguments": c.arguments}})
            })
            .collect();
    }
    if let Some(id) = &m.tool_call_id {
        v["tool_call_id"] = json!(id);
    }
    v
}

/// Longest `Retry-After` worth waiting out inside one `complete`.
const MAX_RETRY_AFTER_SECS: u64 = 10;

/// How long to wait before the one retry: only for a 429 or 503 whose
/// `Retry-After` is a whole number of seconds, at most
/// `MAX_RETRY_AFTER_SECS`. Anything else maps as usual.
fn retry_wait(resp: &reqwest::Response) -> Option<Duration> {
    if !matches!(resp.status().as_u16(), 429 | 503) {
        return None;
    }
    let secs: u64 = resp
        .headers()
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .parse()
        .ok()?;
    (secs <= MAX_RETRY_AFTER_SECS).then(|| Duration::from_secs(secs))
}

fn map_status(id: &str, code: u16) -> CapabilityError {
    match code {
        401 | 403 => CapabilityError::Auth,
        // 402 is "out of credit" (OpenRouter): the same as a spent quota, so a caller fails over.
        402 | 429 => CapabilityError::Quota,
        500..=599 => CapabilityError::Unavailable(format!("ai {id}: HTTP {code}")),
        400 => CapabilityError::Other(RequestRefused(format!("ai {id}: HTTP 400")).into()),
        c => CapabilityError::Other(anyhow::anyhow!("ai {id}: HTTP {c}")),
    }
}

/// `usage.prompt_tokens` / `usage.completion_tokens` from a chat-completions
/// body, plus AvalAI's cost estimate when present. `None` when the body
/// carries no `usage` object (some local servers).
pub fn usage(body: &Value, requested_model: &str) -> Option<AiUsage> {
    let u = body.get("usage")?.as_object()?;
    let tokens = |k: &str| u.get(k).and_then(Value::as_i64).unwrap_or(0).max(0);
    let detail = |obj: &str, k: &str| {
        u.get(obj)
            .and_then(|d| d.get(k))
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0)
    };
    Some(AiUsage {
        prompt_tokens: tokens("prompt_tokens"),
        completion_tokens: tokens("completion_tokens"),
        cost_rial: avalai_cost_rial(body),
        model: body["model"]
            .as_str()
            .filter(|m| !m.is_empty())
            .unwrap_or(requested_model)
            .to_owned(),
        provider: String::new(),
        cached_tokens: detail("prompt_tokens_details", "cached_tokens"),
        reasoning_tokens: detail("completion_tokens_details", "reasoning_tokens"),
        request_id: None,
    })
}

/// AvalAI's documented estimate: a top-level
/// `"estimated_cost": {"unit": "0.0000066000", "irt": 0.76, "exchange_rate": 115250}`
/// next to `usage`, where `irt` is toman. Converted to rials (x10), rounded
/// up. Absent, non-numeric, negative or non-finite: `None`. AvalAI notes the
/// field is not guaranteed and is an estimate (the exact cost is in its
/// transactions lookup API).
fn avalai_cost_rial(body: &Value) -> Option<i64> {
    let irt = &body.get("estimated_cost")?["irt"];
    let toman = irt
        .as_f64()
        .or_else(|| irt.as_str().and_then(|s| s.trim().parse::<f64>().ok()))?;
    (toman.is_finite() && (0.0..1e15).contains(&toman)).then(|| (toman * 10.0).ceil() as i64)
}

#[async_trait]
impl AiProvider for OpenAiCompat {
    fn id(&self) -> &str {
        &self.id
    }

    fn is_local(&self) -> bool {
        self.local
    }

    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        let mut resp = self.send(req).await?;
        if let Some(wait) = retry_wait(&resp) {
            // Release the pooled connection before waiting, not after.
            drop(resp);
            tokio::time::sleep(wait).await;
            resp = self.send(req).await?;
        }
        let status = resp.status();
        if !status.is_success() {
            return Err(map_status(&self.id, status.as_u16()));
        }
        let request_id = ["avalai-request-id", "x-request-id"]
            .iter()
            .find_map(|h| resp.headers().get(*h)?.to_str().ok())
            .map(str::to_owned);
        let body: Value = resp.json().await.map_err(|e| self.transport(e))?;
        let msg = &body["choices"][0]["message"];
        if !msg.is_object() {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "ai {}: response has no choices[0].message",
                self.id
            )));
        }
        let tool_calls = msg["tool_calls"]
            .as_array()
            .map(|calls| {
                calls
                    .iter()
                    .filter_map(|c| {
                        let name = c["function"]["name"].as_str()?;
                        Some(ToolCall {
                            id: c["id"].as_str().unwrap_or_default().to_owned(),
                            name: name.to_owned(),
                            arguments: c["function"]["arguments"]
                                .as_str()
                                .unwrap_or("{}")
                                .to_owned(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(AiResponse {
            content: msg["content"].as_str().unwrap_or_default().to_owned(),
            tool_calls,
            usage: usage(&body, &self.model).map(|u| AiUsage { request_id, ..u }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(base: &str) -> OpenAiCompat {
        OpenAiCompat::new(
            "x".into(),
            base.parse().unwrap(),
            Some("sk-SECRET".into()),
            "m".into(),
            Duration::from_secs(1),
        )
        .unwrap()
    }

    #[test]
    fn a_provider_is_local_only_when_marked() {
        assert!(!p("http://127.0.0.1:8080/v1").is_local());
        assert!(p("http://127.0.0.1:8080/v1").local(true).is_local());
        assert!(!p("http://127.0.0.1:8080/v1").local(false).is_local());
    }

    #[test]
    fn a_loaded_picture_is_an_image_url_part() {
        let mut m = Message::user("قیمت‌ها؟");
        m.pictures.push(karb_core::capability::Picture {
            file: "f1".into(),
            content_type: "image/jpeg".into(),
            bytes: b"abc".to_vec(),
        });
        assert_eq!(
            message_json(&m)["content"],
            json!([
                {"type": "text", "text": "قیمت‌ها؟"},
                {"type": "image_url", "image_url": {"url": "data:image/jpeg;base64,YWJj"}},
            ])
        );
        m.pictures[0].bytes.clear();
        assert_eq!(message_json(&m)["content"], json!("قیمت‌ها؟"));
    }

    #[test]
    fn a_bad_request_is_told_apart() {
        let CapabilityError::Other(e) = map_status("x", 400) else {
            panic!("not Other");
        };
        assert!(e.is::<karb_core::capability::RequestRefused>());
        let CapabilityError::Other(e) = map_status("x", 404) else {
            panic!("not Other");
        };
        assert!(!e.is::<karb_core::capability::RequestRefused>());
    }

    #[test]
    fn url_keeps_base_path() {
        assert_eq!(
            p("https://api.avalai.ir/v1").url().as_str(),
            "https://api.avalai.ir/v1/chat/completions"
        );
        assert_eq!(
            p("http://127.0.0.1:8080/v1/").url().as_str(),
            "http://127.0.0.1:8080/v1/chat/completions"
        );
    }

    #[test]
    fn usage_parses_tokens_and_model() {
        let u = usage(
            &json!({"model": "gpt-4o-mini", "usage": {"prompt_tokens": 120, "completion_tokens": 30}}),
            "m",
        )
        .unwrap();
        assert_eq!((u.prompt_tokens, u.completion_tokens), (120, 30));
        assert_eq!(u.model, "gpt-4o-mini");
        assert_eq!(u.cost_rial, None);
        assert!(usage(&json!({"choices": []}), "m").is_none());
    }

    #[test]
    fn avalai_cost_in_toman_becomes_rial() {
        let body = json!({"usage": {"prompt_tokens": 1, "completion_tokens": 1},
                          "estimated_cost": {"unit": "0.0000066000", "irt": 0.76,
                                             "exchange_rate": 115250}});
        assert_eq!(usage(&body, "m").unwrap().cost_rial, Some(8));
        let body = json!({"usage": {}, "estimated_cost": {"irt": "12.5"}});
        assert_eq!(usage(&body, "m").unwrap().cost_rial, Some(125));
        // only the documented place counts
        let body = json!({"usage": {"estimated_cost": {"irt": 50}}});
        assert_eq!(usage(&body, "m").unwrap().cost_rial, None);
        let body = json!({"usage": {}, "estimated_cost": {"irt": -3}});
        assert_eq!(usage(&body, "m").unwrap().cost_rial, None);
        let body = json!({"usage": {}, "estimated_cost": {"unit": "0.1"}});
        assert_eq!(usage(&body, "m").unwrap().cost_rial, None);
    }

    #[test]
    fn credit_url_uses_the_base_origin() {
        assert_eq!(
            p("https://api.avalai.ir/v1").credit_url().as_str(),
            "https://api.avalai.ir/user/v1/credit"
        );
        assert_eq!(
            p("http://127.0.0.1:8080/v1/?x=1").credit_url().as_str(),
            "http://127.0.0.1:8080/user/v1/credit"
        );
    }

    #[test]
    fn debug_hides_token() {
        let shown = format!("{:?}", p("http://h/v1"));
        assert!(!shown.contains("SECRET"), "{shown}");
    }
}
