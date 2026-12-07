//! OpenAI-compatible chat-completions provider. One implementation serves
//! AvalAI and a local model (llama.cpp, Ollama, vLLM): they differ only in
//! `api_base`, `model` and whether a token is sent.
//!
//! The token is a secret and stays out of every error and `Debug` output.
//! Response bodies are never copied into errors either: a body can echo the
//! prompt, which may hold personal data.

use async_trait::async_trait;
use ground_core::capability::{
    AiProvider, AiRequest, AiResponse, CapabilityError, Message, Role, ToolCall,
};
use serde_json::{Value, json};
use std::time::Duration;

pub struct OpenAiCompat {
    id: String,
    api_base: url::Url,
    token: Option<String>,
    model: String,
    client: reqwest::Client,
}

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
        })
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
        body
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

fn message_json(m: &Message) -> Value {
    let role = match m.role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    };
    let mut v = json!({"role": role, "content": m.content});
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

fn map_status(id: &str, code: u16) -> CapabilityError {
    match code {
        401 | 403 => CapabilityError::Auth,
        429 => CapabilityError::Quota,
        500..=599 => CapabilityError::Unavailable(format!("ai {id}: HTTP {code}")),
        c => CapabilityError::Other(anyhow::anyhow!("ai {id}: HTTP {c}")),
    }
}

#[async_trait]
impl AiProvider for OpenAiCompat {
    fn id(&self) -> &str {
        &self.id
    }

    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        let mut rb = self.client.post(self.url()).json(&self.body(req));
        if let Some(t) = &self.token {
            rb = rb.bearer_auth(t);
        }
        let resp = rb.send().await.map_err(|e| self.transport(e))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(map_status(&self.id, status.as_u16()));
        }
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
    fn debug_hides_token() {
        let shown = format!("{:?}", p("http://h/v1"));
        assert!(!shown.contains("SECRET"), "{shown}");
    }
}
