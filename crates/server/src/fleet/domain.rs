//! A site's own domain, as the control room sees it (#196): which records the
//! business must make, what the name points to now, and whether the host
//! already answers it over HTTPS. Nothing here changes a host or a DNS record.

use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

/// Failed HTTPS checks after which the control room stops asking by itself.
pub const CERT_TRIES: u32 = 6;
/// The least time between two checks of one site's certificate.
pub const CERT_EVERY: Duration = Duration::from_secs(600);
const LIMIT: Duration = Duration::from_secs(5);

/// The names one domain needs records for: what `karb-ctl` routes for a
/// site's host (`write_route`; a test below reads it there).
pub fn names(host: &str) -> [String; 2] {
    [host.to_owned(), format!("www.{host}")]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordState {
    Ok,
    /// The name has no address yet.
    Missing,
    /// An A record that is not this host's.
    Elsewhere,
    /// An AAAA record that is not this host's (the host has no IPv6 address).
    ForeignV6,
    /// This host's A record, and another one beside it.
    Extra,
    /// DNS did not answer in time: nothing is known.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Record {
    pub name: String,
    pub state: RecordState,
    /// What the name answers now.
    pub found: Vec<IpAddr>,
    /// The CDN one of those addresses belongs to.
    pub cdn: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DomainCheck {
    pub host: String,
    /// The A record's value: the host's own address; none = not set on it.
    pub address: Option<Ipv4Addr>,
    pub records: Vec<Record>,
    /// Every name points to the host and nowhere else.
    pub ready: bool,
}

/// Ranges of the CDNs a customer's name is likely to sit behind. Written from
/// memory on 2026-12-23: check against the providers' published lists. They
/// only add a sentence to the panel and decide nothing.
const CDN: &[(&str, [u8; 4], u8)] = &[
    ("Arvan", [185, 143, 232, 0], 22),
    ("Cloudflare", [103, 21, 244, 0], 22),
    ("Cloudflare", [103, 22, 200, 0], 22),
    ("Cloudflare", [103, 31, 4, 0], 22),
    ("Cloudflare", [104, 16, 0, 0], 13),
    ("Cloudflare", [104, 24, 0, 0], 14),
    ("Cloudflare", [108, 162, 192, 0], 18),
    ("Cloudflare", [131, 0, 72, 0], 22),
    ("Cloudflare", [141, 101, 64, 0], 18),
    ("Cloudflare", [162, 158, 0, 0], 15),
    ("Cloudflare", [172, 64, 0, 0], 13),
    ("Cloudflare", [173, 245, 48, 0], 20),
    ("Cloudflare", [188, 114, 96, 0], 20),
    ("Cloudflare", [190, 93, 240, 0], 20),
    ("Cloudflare", [197, 234, 240, 0], 22),
    ("Cloudflare", [198, 41, 128, 0], 17),
];

fn cdn_of(ip: IpAddr) -> Option<&'static str> {
    let IpAddr::V4(ip) = ip else { return None };
    CDN.iter()
        .find(|(_, net, len)| {
            let mask = u32::MAX << (32 - len);
            u32::from(ip) & mask == u32::from(Ipv4Addr::from(*net)) & mask
        })
        .map(|(name, ..)| *name)
}

/// What the two names' answers mean, `found[i]` being those of `names(host)[i]`.
pub fn judge(
    host: &str,
    address: Option<Ipv4Addr>,
    found: [Option<Vec<IpAddr>>; 2],
) -> DomainCheck {
    let records: Vec<Record> = names(host)
        .into_iter()
        .zip(found)
        .map(|(name, found)| {
            let ours = address.map(IpAddr::V4);
            let asked = found.is_some();
            let found = found.unwrap_or_default();
            let state = if !asked {
                RecordState::Unknown
            } else if found.is_empty() {
                RecordState::Missing
            } else if found.iter().any(|a| a.is_ipv4() && Some(*a) != ours) {
                if found.iter().any(|a| Some(*a) == ours) {
                    RecordState::Extra
                } else {
                    RecordState::Elsewhere
                }
            } else if found.iter().any(IpAddr::is_ipv6) {
                RecordState::ForeignV6
            } else {
                RecordState::Ok
            };
            let cdn = found.iter().find_map(|a| cdn_of(*a));
            Record {
                name,
                state,
                found,
                cdn,
            }
        })
        .collect();
    DomainCheck {
        host: host.to_owned(),
        address,
        ready: address.is_some() && records.iter().all(|r| r.state == RecordState::Ok),
        records,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn only_records_that_all_point_to_the_host_are_ready() {
        let ours = Some(Ipv4Addr::new(192, 0, 2, 7));
        let good = vec![ip("192.0.2.7")];
        let check = |a: Vec<IpAddr>, b: Vec<IpAddr>| judge("example.ir", ours, [Some(a), Some(b)]);
        assert!(check(good.clone(), good.clone()).ready);
        for (other, state) in [
            (vec![], RecordState::Missing),
            (vec![ip("192.0.2.8")], RecordState::Elsewhere),
            (
                vec![ip("192.0.2.7"), ip("192.0.2.8")],
                RecordState::Extra,
            ),
            (
                vec![ip("192.0.2.7"), ip("2001:db8::1")],
                RecordState::ForeignV6,
            ),
        ] {
            let c = check(good.clone(), other);
            assert!(!c.ready);
            assert_eq!(c.records[1].state, state);
            assert_eq!(c.records[1].name, "www.example.ir");
        }
        assert!(!judge("example.ir", None, [Some(good.clone()), Some(good.clone())]).ready);
        let silent = judge("example.ir", ours, [Some(good), None]);
        assert_eq!(silent.records[1].state, RecordState::Unknown);
        assert!(!silent.ready);
    }

    #[test]
    fn a_cdn_is_named() {
        let c = judge(
            "a.ir",
            None,
            [
                Some(vec![ip("104.21.3.4")]),
                Some(vec![ip("185.143.233.1")]),
            ],
        );
        assert_eq!(c.records[0].cdn, Some("Cloudflare"));
        assert_eq!(c.records[1].cdn, Some("Arvan"));
        assert_eq!(cdn_of(ip("192.0.2.1")), None);
    }

    #[test]
    fn the_names_asked_for_are_the_ones_karb_ctl_routes() {
        let ctl = include_str!("../../../../deploy/karb-ctl");
        assert!(ctl.contains(r#"for r in "karb-$site:$host" "karb-$site-www:www.$host"; do"#));
        assert_eq!(names("a.ir"), ["a.ir".to_owned(), "www.a.ir".to_owned()]);
    }
}
