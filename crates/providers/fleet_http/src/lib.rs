//! The control room's network: the signed transport to a host agent, the
//! asking of a demo, a name's addresses and a certificate. The traits are
//! `karb-fleet-net`'s.

use async_trait::async_trait;
use karb_core::config::FleetHost;
use karb_fleet_net::{
    Answer, BODY_LIMIT, DemoProbe, INTAKE_HEADER, PROBE_BODY_LIMIT, ProbeFailed, Transport,
    TransportError,
};
use karb_fleet_proto::{SigningKey, new_nonce};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(5);

/// Reads the control room's PKCS#8 signing key. Errors name the config key
/// only, never the file's content.
pub fn load_signing_key(path: &Path) -> anyhow::Result<SigningKey> {
    let bytes = std::fs::read(path).map_err(|e| {
        anyhow::anyhow!(
            "[control_room] signing_key_file {}: cannot read ({})",
            path.display(),
            e.kind()
        )
    })?;
    SigningKey::from_pkcs8(&bytes).map_err(|_| {
        anyhow::anyhow!(
            "[control_room] signing_key_file {}: not a PKCS#8 Ed25519 private key",
            path.display()
        )
    })
}

/// Appends `chunk` to `buf` unless that would pass `cap`.
fn push_capped(buf: &mut Vec<u8>, chunk: &[u8], cap: usize) -> Result<(), TransportError> {
    if buf.len() + chunk.len() > cap {
        return Err(TransportError::Decode("body too large".into()));
    }
    buf.extend_from_slice(chunk);
    Ok(())
}

pub struct HttpTransport {
    client: reqwest::Client,
    key: SigningKey,
}

impl HttpTransport {
    /// Whole-request timeout. The agent gives its ops wrapper up to 20 s
    /// (`karb_agent::CommandOps::TIMEOUT`) before it answers 502; 30 s leaves
    /// a margin for the tunnel, so a slow wrapper reads as `http 502` and
    /// not as `unreachable`.
    pub const TIMEOUT: Duration = Duration::from_secs(30);

    pub fn new(key: SigningKey) -> anyhow::Result<HttpTransport> {
        let client = reqwest::Client::builder()
            .timeout(Self::TIMEOUT)
            // A signed request goes exactly where it was addressed: no
            // redirects, no environment proxy in front of the tunnel.
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(HttpTransport { client, key })
    }
}

/// The agent's origin (`base_url`, whose path config validation pins to
/// `/`) with `path` as the whole path: what is sent is exactly the route
/// path that is signed.
fn target(base: &url::Url, path: &str) -> Result<url::Url, TransportError> {
    if !path.starts_with('/') {
        return Err(TransportError::Unreachable("bad path".into()));
    }
    base.join(path)
        .map_err(|e| TransportError::Unreachable(format!("bad url: {e}")))
}

impl HttpTransport {
    /// One signed request: the agent's route path (and query) as sent,
    /// bound to this host's id, with `body` hashed into the signature. The
    /// agent verifies with its own `host_id`.
    async fn send(
        &self,
        host: &FleetHost,
        method: reqwest::Method,
        path: &str,
        body: &[u8],
    ) -> Result<Vec<u8>, TransportError> {
        let url = target(&host.base_url, path)?;
        let signed_path = match url.query() {
            Some(q) => format!("{}?{q}", url.path()),
            None => url.path().to_owned(),
        };
        let headers = self.key.sign_request(
            &host.id,
            method.as_str(),
            &signed_path,
            body,
            chrono::Utc::now().timestamp(),
            &new_nonce(),
        );
        let mut map = reqwest::header::HeaderMap::new();
        headers.apply(&mut map);
        let mut req = self.client.request(method.clone(), url).headers(map);
        if method != reqwest::Method::GET {
            req = req
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.to_vec());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| TransportError::Unreachable(e.without_url().to_string()))?;
        let status = resp.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TransportError::Auth);
        }
        if !status.is_success() {
            return Err(TransportError::Status(status.as_u16()));
        }
        if resp.content_length().is_some_and(|n| n > BODY_LIMIT as u64) {
            return Err(TransportError::Decode("body too large".into()));
        }
        let mut body = Vec::new();
        let mut resp = resp;
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| TransportError::Unreachable(e.without_url().to_string()))?
        {
            push_capped(&mut body, &chunk, BODY_LIMIT)?;
        }
        Ok(body)
    }
}

#[async_trait]
impl Transport for HttpTransport {
    async fn resolve(&self, name: &str) -> Option<Vec<IpAddr>> {
        resolve(name).await
    }

    async fn https_answers(&self, name: &str, ip: Ipv4Addr) -> bool {
        https_answers(name, ip).await
    }

    async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError> {
        self.send(host, reqwest::Method::GET, path, b"").await
    }

    async fn post(
        &self,
        host: &FleetHost,
        path: &str,
        body: &[u8],
    ) -> Result<Vec<u8>, TransportError> {
        self.send(host, reqwest::Method::POST, path, body).await
    }
}

/// [`HttpProbe`], built at its first use; one that cannot be built reaches
/// nothing.
#[derive(Default)]
pub struct Probe(std::sync::OnceLock<Option<HttpProbe>>);

#[async_trait]
impl karb_fleet_net::DemoProbe for Probe {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        match self.0.get_or_init(|| HttpProbe::new().ok()) {
            Some(probe) => probe.get(url).await,
            None => Err(ProbeFailed::Unreachable),
        }
    }
}

/// The system's resolver.
pub struct Dns;

#[async_trait]
impl karb_fleet_net::Names for Dns {
    async fn resolve(&self, name: &str) -> Option<Vec<IpAddr>> {
        resolve(name).await
    }
}

/// The addresses a name answers with: empty when it has none, `None` when DNS
/// did not answer, which says nothing about the name.
pub async fn resolve(name: &str) -> Option<Vec<IpAddr>> {
    let look = tokio::net::lookup_host((name.to_owned(), 443));
    let found = match tokio::time::timeout(LIMIT, look).await {
        Ok(Ok(found)) => found,
        Ok(Err(e)) if !e.to_string().contains("Temporary failure") => return Some(Vec::new()),
        _ => return None,
    };
    let mut out: Vec<IpAddr> = found.map(|a| a.ip()).collect();
    out.sort();
    out.dedup();
    Some(out)
}

/// Whether `ip` answers `name` over HTTPS with a certificate a browser takes.
/// One request to that address only; no redirect is followed and no body read.
pub async fn https_answers(name: &str, ip: Ipv4Addr) -> bool {
    let client = reqwest::Client::builder()
        .timeout(LIMIT)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .resolve(name, SocketAddr::from((ip, 443)))
        .build();
    match client {
        Ok(client) => client.head(format!("https://{name}/")).send().await.is_ok(),
        Err(_) => false,
    }
}

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// Why no whole answer came.
fn failed(e: reqwest::Error) -> ProbeFailed {
    if e.is_timeout() {
        ProbeFailed::Slow
    } else {
        ProbeFailed::Unreachable
    }
}

pub struct HttpProbe {
    client: reqwest::Client,
}

impl HttpProbe {
    pub fn new() -> anyhow::Result<HttpProbe> {
        HttpProbe::with_timeout(PROBE_TIMEOUT)
    }

    /// `limit` covers each whole request, the body included.
    pub fn with_timeout(limit: Duration) -> anyhow::Result<HttpProbe> {
        let client = reqwest::Client::builder()
            .timeout(limit)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(HttpProbe { client })
    }
}

#[async_trait]
impl DemoProbe for HttpProbe {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        let mut res = self.client.get(url).send().await.map_err(failed)?;
        let status = res.status().as_u16();
        let header = |name: &str| {
            res.headers()
                .get_all(name)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .collect::<Vec<_>>()
                .join(",")
        };
        let (robots, intake) = (header("x-robots-tag"), header(INTAKE_HEADER));
        let location = res
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let mut body = Vec::new();
        let mut truncated = false;
        while let Some(chunk) = res.chunk().await.map_err(failed)? {
            let room = PROBE_BODY_LIMIT - body.len();
            body.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if chunk.len() > room {
                truncated = true;
                break;
            }
        }
        Ok(Answer {
            status,
            robots,
            body: String::from_utf8_lossy(&body).into_owned(),
            truncated,
            intake,
            location,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_the_origin_plus_the_route_path() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        assert_eq!(
            target(&u("http://10.0.0.2:7700/"), "/v1/status")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/v1/status"
        );
        assert_eq!(
            target(&u("http://10.0.0.2:7700/"), "/v1/status?x=1")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/v1/status?x=1"
        );
        assert!(target(&u("http://10.0.0.2:7700/"), "v1/status").is_err());
    }

    /// A signed `POST` as the agent sees it: the agent's own `verify`
    /// accepts the body that was sent and refuses any other body.
    #[tokio::test]
    async fn post_signs_the_body() {
        use axum::{body::Bytes, http::HeaderMap, routing::post};
        use karb_fleet_proto::{SignedHeaders, verify};
        use std::sync::{Arc, Mutex};

        type Seen = Arc<Mutex<Option<(HeaderMap, Vec<u8>)>>>;
        let seen: Seen = Arc::default();
        let keep = seen.clone();
        let app = axum::Router::new().route(
            "/v1/provision",
            post(move |h: HeaderMap, body: Bytes| {
                let keep = keep.clone();
                async move {
                    *keep.lock().unwrap() = Some((h, body.to_vec()));
                    (
                        axum::http::StatusCode::ACCEPTED,
                        r#"{"job_id":"0123456789abcdef0123456789abcdef"}"#,
                    )
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let pkcs8 =
            ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new())
                .unwrap();
        let key = SigningKey::from_pkcs8(pkcs8.as_ref()).unwrap();
        let public = key.public_key();
        let t = HttpTransport::new(key).unwrap();
        let host = FleetHost {
            id: "h1".into(),
            base_url: url::Url::parse(&format!("http://{addr}/")).unwrap(),
            transport: "http".into(),
        };
        let body = br#"{"job_id":"0123456789abcdef0123456789abcdef","site":"demo"}"#;
        let answer = t.post(&host, "/v1/provision", body).await.unwrap();
        assert!(String::from_utf8_lossy(&answer).contains("job_id"));

        let (headers, got) = seen.lock().unwrap().take().unwrap();
        assert_eq!(got, body);
        assert_eq!(headers["content-type"], "application/json");
        let signed = SignedHeaders::from_headers(&headers).unwrap();
        verify(&[public], "h1", "POST", "/v1/provision", &got, &signed).unwrap();
        // A changed body, another verb or another host is refused.
        assert!(verify(&[public], "h1", "POST", "/v1/provision", b"{}", &signed).is_err());
        assert!(verify(&[public], "h1", "GET", "/v1/provision", &got, &signed).is_err());
        assert!(verify(&[public], "h2", "POST", "/v1/provision", &got, &signed).is_err());
    }

    #[test]
    fn timeout_outlasts_the_agent_ops_timeout() {
        assert_eq!(HttpTransport::TIMEOUT, Duration::from_secs(30));
    }

    #[test]
    fn body_cap() {
        let mut buf = Vec::new();
        push_capped(&mut buf, &[0; 6], 10).unwrap();
        push_capped(&mut buf, &[0; 4], 10).unwrap();
        assert_eq!(buf.len(), 10);
        assert_eq!(
            push_capped(&mut buf, &[0; 1], 10).unwrap_err().kind(),
            "decode"
        );
    }
}
