//! Who a request comes from (ADR 0050): the peer of the connection, or, when the peer is one
//! of the trusted proxies, the address its `X-Forwarded-For` names.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::str::FromStr;

use axum::RequestExt;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::Response;

use crate::AppState;

const FORWARDED_FOR: &str = "x-forwarded-for";

/// An address or a network (`10.0.0.0/8`, `fd00::/8`, `::1`). A bare address is a network of
/// one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cidr {
    net: IpAddr,
    prefix: u8,
}

impl Cidr {
    /// A network of this one address.
    #[must_use]
    pub const fn host(ip: IpAddr) -> Self {
        let prefix = if ip.is_ipv4() { 32 } else { 128 };
        Self { net: ip, prefix }
    }

    /// Whether `ip` is in this network. An IPv4-mapped IPv6 address counts as the IPv4 one.
    #[must_use]
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.net, ip.to_canonical()) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                mask_v4(u32::from(net), self.prefix) == mask_v4(u32::from(ip), self.prefix)
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                mask_v6(u128::from(net), self.prefix) == mask_v6(u128::from(ip), self.prefix)
            }
            _ => false,
        }
    }
}

const fn mask_v4(bits: u32, prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        bits & (u32::MAX << (32 - prefix as u32))
    }
}

const fn mask_v6(bits: u128, prefix: u8) -> u128 {
    if prefix == 0 {
        0
    } else {
        bits & (u128::MAX << (128 - prefix as u32))
    }
}

impl FromStr for Cidr {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        let (addr, prefix) = match text.split_once('/') {
            Some((addr, prefix)) => (addr, Some(prefix)),
            None => (text, None),
        };
        let net: IpAddr = addr.parse().map_err(|_| {
            format!("{text:?} is not an IP address or a network such as 10.0.0.0/8")
        })?;
        let max = if net.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            None => max,
            Some(prefix) => prefix
                .parse::<u8>()
                .ok()
                .filter(|p| *p <= max)
                .ok_or_else(|| format!("{text:?} has a prefix length outside 0..={max}"))?,
        };
        // An IPv4-mapped network is the IPv4 one, as `contains` reads the addresses.
        if let IpAddr::V6(v6) = net
            && let Some(v4) = v6.to_ipv4_mapped()
        {
            let prefix = prefix.checked_sub(96).ok_or_else(|| {
                format!("{text:?} is an IPv4-mapped network with a prefix under 96")
            })?;
            return Ok(Self {
                net: v4.into(),
                prefix,
            });
        }
        Ok(Self { net, prefix })
    }
}

/// The proxies whose `X-Forwarded-For` is believed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrustedProxies(Vec<Cidr>);

impl TrustedProxies {
    /// Loopback only: Tailscale Serve and a proxy on the host work without configuring it.
    pub(crate) fn loopback() -> Self {
        Self(vec![
            Cidr {
                net: Ipv4Addr::LOCALHOST.into(),
                prefix: 8,
            },
            Cidr::host(Ipv6Addr::LOCALHOST.into()),
        ])
    }

    pub(crate) const fn new(list: Vec<Cidr>) -> Self {
        Self(list)
    }

    fn trusts(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|cidr| cidr.contains(ip))
    }

    /// The client behind `peer`. If `peer` is trusted, the entries of `X-Forwarded-For` are
    /// walked from right to left, skipping trusted proxies: the first one that is not one is
    /// the client, because everything to its left was written by it. When every entry is a
    /// proxy, the leftmost is the client. An entry may carry a port, which is ignored. An
    /// entry that is not an address ends the walk at the hop before it, which is the last one
    /// that can be vouched for.
    fn client(&self, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
        if !self.trusts(peer) {
            return peer;
        }
        let entries: Vec<&str> = headers
            .get_all(FORWARDED_FOR)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .map(str::trim)
            .collect();
        let mut client = peer;
        for entry in entries.into_iter().rev() {
            let Some(ip) = parse_entry(entry) else {
                tracing::debug!(entry, "X-Forwarded-For entry is not an address");
                return client;
            };
            client = ip.to_canonical();
            if !self.trusts(client) {
                break;
            }
        }
        client
    }
}

/// The address of an `X-Forwarded-For` entry: a bare address, an address with a port
/// (`1.2.3.4:5678`, `[2001:db8::1]:443`) or a bracketed IPv6 address without one.
fn parse_entry(entry: &str) -> Option<IpAddr> {
    entry
        .parse::<IpAddr>()
        .ok()
        .or_else(|| entry.parse::<SocketAddr>().ok().map(|s| s.ip()))
        .or_else(|| entry.strip_prefix('[')?.strip_suffix(']')?.parse().ok())
}

/// Where a request comes from, in the request's extensions.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Client {
    /// The resolved address.
    pub(crate) ip: IpAddr,
    /// The request carries `X-Forwarded-For`, so it went through a proxy.
    pub(crate) forwarded: bool,
    /// The peer is a trusted proxy beyond loopback and sent no `X-Forwarded-For`, so every
    /// client behind it looks like one.
    pub(crate) blind_proxy: bool,
}

/// Puts the [`Client`] of the request in its extensions. Without a `ConnectInfo` the peer is
/// unknown, which only a router called directly lacks (tests do it with `MockConnectInfo`):
/// the client is the unspecified address, trusted as nothing and not looked up in the
/// proxies.
pub(crate) async fn resolve(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let forwarded = req.headers().contains_key(FORWARDED_FOR);
    let client = match req.extract_parts::<ConnectInfo<SocketAddr>>().await {
        Ok(ConnectInfo(peer)) => {
            let peer = peer.ip().to_canonical();
            let proxies = state.trusted_proxies();
            Client {
                ip: proxies.client(peer, req.headers()),
                forwarded,
                blind_proxy: !forwarded && !peer.is_loopback() && proxies.trusts(peer),
            }
        }
        Err(_) => Client {
            ip: Ipv4Addr::UNSPECIFIED.into(),
            forwarded,
            blind_proxy: false,
        },
    };
    req.extensions_mut().insert(client);
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    fn headers(values: &[&str]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for value in values {
            map.append(FORWARDED_FOR, value.parse().unwrap());
        }
        map
    }

    #[test]
    fn networks_parse_and_match() {
        let net: Cidr = "10.1.0.0/16".parse().unwrap();
        assert!(net.contains(ip("10.1.200.3")));
        assert!(!net.contains(ip("10.2.0.1")));
        let one: Cidr = "192.0.2.7".parse().unwrap();
        assert!(one.contains(ip("192.0.2.7")) && !one.contains(ip("192.0.2.8")));
        let v6: Cidr = "fd00::/8".parse().unwrap();
        assert!(v6.contains(ip("fd12::1")) && !v6.contains(ip("fe80::1")));
        assert!(!v6.contains(ip("10.1.0.1")), "families do not mix");
        let all: Cidr = "0.0.0.0/0".parse().unwrap();
        assert!(all.contains(ip("8.8.8.8")));
        let all6: Cidr = "::/0".parse().unwrap();
        assert!(all6.contains(ip("2001:db8::1")));
        let mapped: Cidr = "127.0.0.1".parse().unwrap();
        assert!(mapped.contains(ip("::ffff:127.0.0.1")));
        for bad in [
            "",
            "nope",
            "10.0.0.0/33",
            "::/129",
            "10.0.0.0/x",
            "10.0.0.0/",
        ] {
            assert!(bad.parse::<Cidr>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn an_ipv4_mapped_network_is_the_ipv4_one() {
        let mapped: Cidr = "::ffff:10.0.0.0/104".parse().unwrap();
        assert_eq!(mapped, "10.0.0.0/8".parse().unwrap());
        assert!(mapped.contains(ip("10.1.2.3")) && !mapped.contains(ip("11.0.0.1")));
        let host: Cidr = "::ffff:192.0.2.7".parse().unwrap();
        assert_eq!(host, Cidr::host(ip("192.0.2.7")));
    }

    #[test]
    fn a_mapped_network_under_96_is_refused() {
        let err = "::ffff:10.0.0.0/95".parse::<Cidr>().unwrap_err();
        assert!(err.contains("prefix under 96"), "{err}");
    }

    #[test]
    fn the_header_of_an_untrusted_peer_is_ignored() {
        let proxies = TrustedProxies::loopback();
        let h = headers(&["198.51.100.9"]);
        assert_eq!(proxies.client(ip("192.0.2.1"), &h), ip("192.0.2.1"));
        assert_eq!(proxies.client(ip("127.0.0.1"), &h), ip("198.51.100.9"));
        assert_eq!(proxies.client(ip("::1"), &h), ip("198.51.100.9"));
        assert_eq!(
            proxies.client(ip("127.0.0.1"), &HeaderMap::new()),
            ip("127.0.0.1")
        );
    }

    #[test]
    fn the_header_is_walked_from_the_right_skipping_proxies() {
        let proxies = TrustedProxies::new(vec!["10.0.0.0/8".parse().unwrap()]);
        // The client forged the first entry; the proxy appended the real one.
        let h = headers(&["1.1.1.1, 198.51.100.9", "10.0.0.2"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &h), ip("198.51.100.9"));
        let all_proxies = headers(&["10.0.0.5, 10.0.0.2"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &all_proxies), ip("10.0.0.5"));
        let garbage = headers(&["1.1.1.1, not-an-ip, 10.0.0.2"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &garbage), ip("10.0.0.2"));
        let mapped = headers(&["::ffff:198.51.100.9"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &mapped), ip("198.51.100.9"));
    }

    #[test]
    fn an_ipv4_entry_with_a_port_names_the_client() {
        let proxies = TrustedProxies::new(vec!["10.0.0.0/8".parse().unwrap()]);
        let h = headers(&["198.51.100.9:5678"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &h), ip("198.51.100.9"));
    }

    #[test]
    fn a_bracketed_ipv6_entry_with_or_without_a_port_names_the_client() {
        let proxies = TrustedProxies::new(vec!["10.0.0.0/8".parse().unwrap()]);
        for entry in ["[2001:db8::1]:443", "[2001:db8::1]"] {
            let h = headers(&[entry]);
            assert_eq!(proxies.client(ip("10.0.0.1"), &h), ip("2001:db8::1"));
        }
    }

    #[test]
    fn a_trusted_proxy_with_a_port_is_skipped() {
        let proxies = TrustedProxies::new(vec!["10.0.0.0/8".parse().unwrap()]);
        let h = headers(&["198.51.100.9, 10.0.0.2:80"]);
        assert_eq!(proxies.client(ip("10.0.0.1"), &h), ip("198.51.100.9"));
    }
}
