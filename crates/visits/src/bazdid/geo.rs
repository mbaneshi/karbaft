//! City and province from an IPv4 address, looked up in memory in a vendored
//! table (`assets/geo/ipv4-geo.bin`, built by `assets/geo/build.mjs` from
//! DB-IP's "IP to City Lite", CC BY 4.0 — see `NOTICE`). The address is
//! only read here and never kept.
//!
//! Iranian ranges carry province (ISO 3166-2) and city; other ranges only a
//! country, at /16 granularity. IPv6 and private addresses are unknown.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::OnceLock;

static DATA: &[u8] = include_bytes!("../../assets/geo/ipv4-geo.bin");

/// Where an address is, as far as the table knows. Empty strings = unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Place {
    pub country: &'static str,
    pub province: &'static str,
    pub city: &'static str,
}

struct Table {
    places: Vec<Place>,
    starts: Vec<u32>,
    place_of: Vec<u16>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| parse(DATA).expect("vendored geo table is well-formed"))
}

fn parse(d: &'static [u8]) -> Option<Table> {
    let u32_at = |o: usize| {
        d.get(o..o + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    };
    if d.get(..4)? != b"BZG1" {
        return None;
    }
    let len = u32_at(4)? as usize;
    let text = std::str::from_utf8(d.get(8..8 + len)?).ok()?;
    let places = text
        .split('\n')
        .map(|l| {
            let mut f = l.split('\t');
            Place {
                country: f.next().unwrap_or_default(),
                province: f.next().unwrap_or_default(),
                city: f.next().unwrap_or_default(),
            }
        })
        .collect::<Vec<_>>();
    let mut o = 8 + len;
    let n = u32_at(o)? as usize;
    o += 4;
    let mut starts = Vec::with_capacity(n);
    let mut place_of = Vec::with_capacity(n);
    for _ in 0..n {
        starts.push(u32_at(o)?);
        let p = d.get(o + 4..o + 6)?;
        let p = u16::from_be_bytes([p[0], p[1]]);
        if usize::from(p) >= places.len() {
            return None;
        }
        place_of.push(p);
        o += 6;
    }
    Some(Table {
        places,
        starts,
        place_of,
    })
}

/// Looks an address up; private, loopback and IPv6 addresses are unknown.
pub fn lookup(ip: IpAddr) -> Place {
    match ip.to_canonical() {
        IpAddr::V4(v4) if is_public(v4) => lookup_v4(v4),
        _ => Place::default(),
    }
}

fn is_public(ip: Ipv4Addr) -> bool {
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.octets()[0] == 100 && (ip.octets()[1] & 0xc0) == 64)
}

fn lookup_v4(ip: Ipv4Addr) -> Place {
    let t = table();
    let ip = u32::from(ip);
    let i = t.starts.partition_point(|s| *s <= ip);
    i.checked_sub(1)
        .map(|i| t.places[usize::from(t.place_of[i])])
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> Place {
        lookup(s.parse().unwrap())
    }

    #[test]
    fn iranian_addresses_have_province_and_city() {
        let p = at("2.182.214.10");
        assert_eq!((p.country, p.province, p.city), ("IR", "IR-07", "شیراز"));
        let p = at("2.57.3.1");
        assert_eq!((p.country, p.province, p.city), ("IR", "IR-23", "تهران"));
    }

    #[test]
    fn others_have_a_country_only() {
        let p = at("8.8.8.8");
        assert_eq!((p.country, p.province, p.city), ("US", "", ""));
    }

    #[test]
    fn private_and_v6_are_unknown() {
        for a in ["10.0.0.1", "127.0.0.1", "192.168.1.1", "::1", "2001:db8::1"] {
            assert_eq!(at(a), Place::default(), "{a}");
        }
    }

    #[test]
    fn the_table_covers_every_address() {
        let t = table();
        assert_eq!(t.starts.first(), Some(&0));
        assert!(t.starts.windows(2).all(|w| w[0] < w[1]));
    }
}
