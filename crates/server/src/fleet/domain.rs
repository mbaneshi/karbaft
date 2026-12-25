//! A site's own domain, as the control room sees it (#196): which records the
//! business must make, what the name points to now, and whether the host
//! already answers it over HTTPS. Nothing here changes a host or a DNS record.

use serde::Serialize;
use std::borrow::Cow;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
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
    /// The CDN one of those addresses belongs to ([`name_cdns`]).
    pub cdn: Option<String>,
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

/// The shipped list: the providers' ranges, their sources and the date are in
/// the file. It only chooses the panel's sentence and decides nothing.
const CDN: &str = include_str!("../../../../deploy/cdn-ranges.txt");
/// A file of this name in the data folder replaces the shipped list.
const CDN_FILE: &str = "cdn-ranges.txt";

/// Whose range holds `ip`, in a list of `provider range` lines. A line that
/// does not read is passed over.
fn cdn_of(list: &str, ip: IpAddr) -> Option<String> {
    list.lines().find_map(|line| {
        let (name, range) = line.split_once(' ')?;
        let (net, len) = range.trim().split_once('/')?;
        let (net, len): (IpAddr, u32) = (net.parse().ok()?, len.parse().ok()?);
        let inside = match (net, ip) {
            (IpAddr::V4(net), IpAddr::V4(ip)) if (1..=32).contains(&len) => {
                (u32::from(net) ^ u32::from(ip)) >> (32 - len) == 0
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) if (1..=128).contains(&len) => {
                (u128::from(net) ^ u128::from(ip)) >> (128 - len) == 0
            }
            _ => false,
        };
        (inside && !name.starts_with('#')).then(|| name.to_owned())
    })
}

/// The data folder's list where it names at least one range; the shipped one
/// otherwise, said in the log when a file is there and gives nothing.
fn cdn_list(data_dir: &Path) -> Cow<'static, str> {
    match std::fs::read_to_string(data_dir.join(CDN_FILE)) {
        Ok(own) if own.lines().any(reads) => Cow::Owned(own),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Cow::Borrowed(CDN),
        _ => {
            tracing::warn!("{CDN_FILE} gives no range: the shipped list is used");
            Cow::Borrowed(CDN)
        }
    }
}

/// Whether one line of a list names a range.
fn reads(line: &str) -> bool {
    let net = line
        .split_once(' ')
        .and_then(|(_, range)| range.trim().split_once('/'))
        .and_then(|(net, _)| net.parse::<IpAddr>().ok());
    !line.starts_with('#') && net.is_some_and(|net| cdn_of(line, net).is_some())
}

/// Names the CDN each record's addresses belong to.
pub fn name_cdns(check: &mut DomainCheck, data_dir: &Path) {
    let list = cdn_list(data_dir);
    for record in &mut check.records {
        record.cdn = record.found.iter().find_map(|a| cdn_of(&list, *a));
    }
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
            Record {
                name,
                state,
                found,
                cdn: None,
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
            (vec![ip("192.0.2.7"), ip("192.0.2.8")], RecordState::Extra),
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
    fn a_cdn_is_named_from_the_list_and_a_file_replaces_it() {
        for (address, name) in [
            ("104.21.3.4", Some("Cloudflare")),
            ("2606:4700::1", Some("Cloudflare")),
            ("185.143.233.1", Some("ArvanCloud")),
            ("188.229.116.17", Some("ArvanCloud")),
            ("188.229.116.20", None),
            ("192.0.2.1", None),
        ] {
            assert_eq!(cdn_of(CDN, ip(address)).as_deref(), name, "{address}");
        }
        // Every line of the shipped list reads.
        for line in CDN.lines().filter(|l| !l.starts_with('#')) {
            let range = line.split_once(' ').unwrap().1;
            let net = ip(range.split_once('/').unwrap().0);
            assert!(cdn_of(line, net).is_some(), "{line}");
        }
        let dir = tempfile::tempdir().unwrap();
        let found = [Some(vec![ip("192.0.2.1")]), Some(vec![ip("104.21.3.4")])];
        let mut check = judge("a.ir", None, found);
        name_cdns(&mut check, dir.path());
        assert_eq!(check.records[1].cdn.as_deref(), Some("Cloudflare"));
        // A file that says nothing does not take the names away.
        for useless in ["", "# only a comment\n", "broken\n"] {
            std::fs::write(dir.path().join(CDN_FILE), useless).unwrap();
            name_cdns(&mut check, dir.path());
            assert_eq!(check.records[1].cdn.as_deref(), Some("Cloudflare"));
        }
        std::fs::write(dir.path().join(CDN_FILE), "Other 192.0.2.0/24\nbroken\n").unwrap();
        name_cdns(&mut check, dir.path());
        assert_eq!(check.records[0].cdn.as_deref(), Some("Other"));
        assert_eq!(check.records[1].cdn, None);
    }

    #[test]
    fn the_names_asked_for_are_the_ones_karb_ctl_routes() {
        let ctl = include_str!("../../../../deploy/karb-ctl");
        assert!(ctl.contains(r#"for r in "karb-$site:$host" "karb-$site-www:www.$host"; do"#));
        assert_eq!(names("a.ir"), ["a.ir".to_owned(), "www.a.ir".to_owned()]);
    }
}
