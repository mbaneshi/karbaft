//! The control room's reads of one site: what it used, and what its domain's
//! DNS says.

use crate::Room;
use crate::store::report_table;
use crate::usage::month;
use karb_core::sdk::{Address, Answer, Refuse, Request, Value, Who, async_trait, json};
use karb_fleet_net::domain;
use karb_fleet_proto::StatusReport;

fn asked<'r>(req: &'r Request, name: &str) -> Result<&'r str, Refuse> {
    let value = req.query.get(name).map(String::as_str);
    value.ok_or(Refuse::Said {
        status: 400,
        code: "bad_request",
        text: format!("{name} is asked for"),
    })
}

fn answer(body: Value) -> Result<Answer, Refuse> {
    Ok(Answer::Data { status: 200, body })
}

/// `GET /v1/fleet/usage?host=&site=`: `{ days }`, the last 31 days of one
/// site, newest first.
pub(crate) struct Usage;

#[async_trait]
impl Address for Usage {
    fn path(&self) -> &'static str {
        "/v1/fleet/usage"
    }

    fn who(&self) -> Who {
        Who::Person(&["fleet:read"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let (host, site) = (asked(&req, "host")?, asked(&req, "site")?);
        let mut read = req.read().await?;
        let days = month(&mut read, host, site).await?;
        answer(json!({ "days": days.iter().map(|d| d.to_json()).collect::<Vec<_>>() }))
    }
}

/// `GET /v1/fleet/domain?id=&host=`: what the business must put in its DNS
/// for `host`, and what is there now. Looks only; needs `fleet:lifecycle`,
/// like the command that connects.
pub(crate) struct Domain(pub(crate) Room);

#[async_trait]
impl Address for Domain {
    fn path(&self) -> &'static str {
        "/v1/fleet/domain"
    }

    fn who(&self) -> Who {
        Who::Person(&["fleet:lifecycle"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let id = asked(&req, "id")?;
        let host = asked(&req, "host")?.trim().to_ascii_lowercase();
        if !karb_fleet_proto::valid_host(&host) {
            return Err(Refuse::Said {
                status: 422,
                code: "invalid",
                text: "not a domain name".into(),
            });
        }
        let mut read = req.read().await?;
        let request = read.records().get("fleet_site_request", id).await?;
        let request = request.ok_or(Refuse::NotFound)?;
        let host_id = request["data"]["host_id"].as_str().unwrap_or_default();
        let report = read.row(&report_table(), host_id).await?;
        // The address the host's last report gave, if it gave one.
        let address = report
            .and_then(|r| serde_json::from_str::<StatusReport>(r["report_json"].as_str()?).ok())
            .and_then(|r| r.public_ipv4?.parse().ok());
        drop(read);
        let [a, b] = domain::names(&host);
        let found = [
            self.0.names.resolve(&a).await,
            self.0.names.resolve(&b).await,
        ];
        let mut check = domain::judge(&host, address, found);
        domain::name_cdns(&mut check, &self.0.data_dir);
        answer(serde_json::to_value(check).map_err(|e| Refuse::Failed(e.to_string()))?)
    }
}
