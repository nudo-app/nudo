//! What a nudod without a token refuses: the requests a web page could make.
//!
//! Any page open in a browser on this machine can send nudod a "simple" request (a `GET`,
//! or a `POST` with a text or form body) without a CORS preflight. It cannot read the
//! answer, but a write lands. With DNS rebinding, where the page's own domain starts
//! resolving to 127.0.0.1, the browser even takes nudod for the page's origin and lets the
//! page read the answers too. Three checks close both ways in:
//!
//! - **Host**, only on a loopback bind: it must be `localhost` or a loopback IP. A
//!   rebinding request carries the attacker's domain there.
//! - **Origin**: when a browser says which page sent the request, that page must be
//!   served from this machine.
//! - **Client header** on writes ([`CLIENT_HEADER`]): a page can only add a custom header
//!   after a preflight, and nudod answers none.
//!
//! None of this runs with a token: a browser cannot attach the bearer to a cross-site
//! request, and a server with a token is reached by other names (a tailnet name behind
//! Tailscale Serve, a reverse proxy).

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use axum::http::uri::Authority;
use axum::http::{HeaderMap, Method, Uri, header};
use nudo_core::api::CLIENT_HEADER;

/// Why a request to a server without a token is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The request is addressed to a name other than this machine's.
    Host,
    /// A browser sent it from a page served elsewhere.
    Origin,
    /// A write without [`CLIENT_HEADER`].
    ClientHeader,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Host => write!(
                f,
                "without a token, this server only answers requests addressed to localhost \
                 or a loopback IP; use one of those or set a token"
            ),
            Self::Origin => write!(
                f,
                "without a token, this server refuses requests from web pages served elsewhere"
            ),
            Self::ClientHeader => write!(
                f,
                "without a token, writes need the {CLIENT_HEADER} header that nudo clients send"
            ),
        }
    }
}

impl Refusal {
    /// The text for `POST /pair`, which answers without a session whatever the server's
    /// mode: [`Refusal`]'s own text talks about a server without a token.
    pub(crate) fn for_pairing(self) -> String {
        match self {
            Self::Host => "pairing needs a request addressed to this machine".into(),
            Self::Origin => "pairing refuses requests from web pages served elsewhere".into(),
            Self::ClientHeader => {
                format!("pairing needs the {CLIENT_HEADER} header that nudo clients send")
            }
        }
    }
}

/// Why this request must be refused, or `None` to let it through. Only for a server
/// without a token. `check_host` is off when nudod listens beyond loopback, where clients
/// reach it by a tailnet or LAN name.
pub(crate) fn refusal(
    method: &Method,
    headers: &HeaderMap,
    uri: &Uri,
    check_host: bool,
) -> Option<Refusal> {
    if check_host && !addressed_to_this_machine(headers, uri) {
        return Some(Refusal::Host);
    }
    let foreign_origin = headers
        .get_all(header::ORIGIN)
        .iter()
        .any(|origin| !origin.to_str().is_ok_and(is_local_origin));
    if foreign_origin {
        return Some(Refusal::Origin);
    }
    let reads = matches!(*method, Method::GET | Method::HEAD);
    if !reads && !headers.contains_key(CLIENT_HEADER) {
        return Some(Refusal::ClientHeader);
    }
    None
}

/// Whether every authority the request carries names this machine: the `Host` header and,
/// when the request line has the absolute form (`GET http://host/tasks`), the URI's. HTTP/2
/// would carry it there too, but nudod serves only HTTP/1.1. A request with neither passes:
/// a browser always sends a `Host`.
fn addressed_to_this_machine(headers: &HeaderMap, uri: &Uri) -> bool {
    let hosts = headers
        .get_all(header::HOST)
        .iter()
        .all(|host| host.to_str().is_ok_and(is_local_host));
    hosts
        && uri
            .authority()
            .is_none_or(|uri| is_local_host(uri.as_str()))
}

/// `localhost` in any case, or a loopback IP literal, with any port or none. Only a name
/// can be rebound, so any loopback IP is safe. `0.0.0.0` is not loopback, and neither is
/// `localhost.` or any subdomain of it.
fn is_local_host(authority: &str) -> bool {
    // Userinfo has no place in a host, and `Authority::host` indexes the first byte.
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let Ok(authority) = authority.parse::<Authority>() else {
        return false;
    };
    let host = authority.host();
    let ip = match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        Some(v6) => v6.parse::<Ipv6Addr>().map(IpAddr::V6),
        None => host.parse::<Ipv4Addr>().map(IpAddr::V4),
    };
    match ip {
        Ok(ip) => ip.is_loopback(),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    }
}

/// The origin of a page served from this machine: `http` or `https`, a host as in
/// [`is_local_host`], and nothing after it. `null`, which sandboxed pages and `file:` URLs
/// send, is not one.
fn is_local_origin(origin: &str) -> bool {
    let Ok(uri) = origin.parse::<Uri>() else {
        return false;
    };
    let web = matches!(uri.scheme_str(), Some("http" | "https"));
    let bare = matches!(uri.path(), "" | "/") && uri.query().is_none();
    web && bare && uri.authority().is_some_and(|a| is_local_host(a.as_str()))
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn local_hosts_are_localhost_and_loopback_ips() {
        for host in [
            "localhost",
            "LOCALHOST:7878",
            "LocalHost:1",
            "127.0.0.1",
            "127.0.0.1:7878",
            "127.1.2.3:80",
            "[::1]",
            "[::1]:7878",
            "[0:0:0:0:0:0:0:1]:7878",
        ] {
            assert!(is_local_host(host), "{host}");
        }
    }

    #[test]
    fn other_hosts_are_not_local() {
        for host in [
            "",
            ":7878",
            "attacker.example",
            "attacker.example:7878",
            "localhost.",
            "localhost.:7878",
            "localhost.attacker.example",
            "app.localhost",
            "127.0.0.1.nip.io",
            "0.0.0.0:7878",
            "192.168.1.10:7878",
            "[::]:7878",
            "[::ffff:127.0.0.1]:7878",
            "::1",
            "[127.0.0.1]:7878",
            "[::1",
            "localhost@attacker.example",
            "attacker.example@localhost",
            "user:pass@127.0.0.1:7878",
            "local host",
            "localhost/",
            "2130706433",
        ] {
            assert!(!is_local_host(host), "{host}");
        }
    }

    #[test]
    fn local_origins_are_web_pages_on_this_machine() {
        for origin in [
            "http://localhost",
            "http://localhost:5173",
            "https://localhost:5173",
            "http://LOCALHOST:5173",
            "http://127.0.0.1:7878",
            "http://[::1]:7878",
            "http://localhost:5173/",
        ] {
            assert!(is_local_origin(origin), "{origin}");
        }
    }

    #[test]
    fn other_origins_are_not_local() {
        for origin in [
            "",
            "null",
            "localhost",
            "localhost:5173",
            "https://evil.example",
            "http://evil.example:7878",
            "http://localhost.evil.example",
            "http://localhost@evil.example",
            "http://evil.example@localhost",
            "file:///tmp/page.html",
            "ws://localhost:7878",
            "chrome-extension://abcdef",
            "http://localhost:5173/page",
            "http://localhost:5173?x=1",
            "http://0.0.0.0:7878",
        ] {
            assert!(!is_local_origin(origin), "{origin}");
        }
    }

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.append(*name, HeaderValue::from_static(value));
        }
        headers
    }

    fn check(
        method: &Method,
        pairs: &[(&'static str, &'static str)],
        uri: &str,
    ) -> Option<Refusal> {
        refusal(method, &headers(pairs), &uri.parse().unwrap(), true)
    }

    #[test]
    fn the_host_must_name_this_machine() {
        assert_eq!(
            check(&Method::GET, &[("host", "localhost:7878")], "/tasks"),
            None
        );
        assert_eq!(check(&Method::GET, &[], "/tasks"), None);
        let refused = Some(Refusal::Host);
        assert_eq!(
            check(&Method::GET, &[("host", "evil.example")], "/tasks"),
            refused
        );
        assert_eq!(check(&Method::GET, &[("host", "")], "/tasks"), refused);
        // Every Host counts, not only the first.
        let two = [("host", "localhost"), ("host", "evil.example")];
        assert_eq!(check(&Method::GET, &two, "/tasks"), refused);
        // An absolute-form request line puts the authority in the URI.
        assert_eq!(
            check(&Method::GET, &[], "http://evil.example/tasks"),
            refused
        );
        let mixed = [("host", "localhost")];
        assert_eq!(
            check(&Method::GET, &mixed, "http://evil.example/tasks"),
            refused
        );
        assert_eq!(
            check(&Method::GET, &[], "http://127.0.0.1:7878/tasks"),
            None
        );
        // A value that is not text names nothing.
        let mut binary = HeaderMap::new();
        binary.insert(
            header::HOST,
            HeaderValue::from_bytes(b"\xfflocalhost").unwrap(),
        );
        let uri = "/tasks".parse().unwrap();
        assert_eq!(refusal(&Method::GET, &binary, &uri, true), refused);
    }

    #[test]
    fn the_host_is_not_checked_off_loopback() {
        let tailnet = headers(&[("host", "nudo.tailnet.example"), (CLIENT_HEADER, "test")]);
        let uri = "/tasks".parse().unwrap();
        assert_eq!(refusal(&Method::GET, &tailnet, &uri, false), None);
        assert_eq!(refusal(&Method::POST, &tailnet, &uri, false), None);
        // The other two checks still apply.
        let page = headers(&[
            ("host", "nudo.tailnet.example"),
            ("origin", "https://evil.example"),
        ]);
        assert_eq!(
            refusal(&Method::GET, &page, &uri, false),
            Some(Refusal::Origin)
        );
        let bare = headers(&[("host", "nudo.tailnet.example")]);
        assert_eq!(
            refusal(&Method::POST, &bare, &uri, false),
            Some(Refusal::ClientHeader)
        );
    }

    #[test]
    fn an_origin_must_be_a_page_on_this_machine() {
        let local = [("origin", "http://localhost:5173")];
        assert_eq!(check(&Method::GET, &local, "/tasks"), None);
        for origin in ["https://evil.example", "null"] {
            let pairs = [("origin", origin), (CLIENT_HEADER, "test")];
            assert_eq!(
                check(&Method::POST, &pairs, "/shutdown"),
                Some(Refusal::Origin),
                "{origin}"
            );
        }
        let two = [
            ("origin", "http://localhost"),
            ("origin", "https://evil.example"),
        ];
        assert_eq!(check(&Method::GET, &two, "/tasks"), Some(Refusal::Origin));
    }

    #[test]
    fn writes_need_the_client_header() {
        for method in [Method::POST, Method::PATCH, Method::DELETE, Method::PUT] {
            assert_eq!(
                check(&method, &[], "/tasks"),
                Some(Refusal::ClientHeader),
                "{method}"
            );
            let pairs = [(CLIENT_HEADER, "")];
            assert_eq!(check(&method, &pairs, "/tasks"), None, "{method}");
        }
        assert_eq!(check(&Method::GET, &[], "/tasks"), None);
        assert_eq!(check(&Method::HEAD, &[], "/tasks"), None);
    }

    #[test]
    fn the_host_is_checked_first_then_the_origin() {
        let all = [("host", "evil.example"), ("origin", "https://evil.example")];
        assert_eq!(check(&Method::POST, &all, "/shutdown"), Some(Refusal::Host));
        let origin = [("origin", "https://evil.example")];
        assert_eq!(
            check(&Method::POST, &origin, "/shutdown"),
            Some(Refusal::Origin)
        );
    }

    #[test]
    fn every_refusal_says_why() {
        assert!(Refusal::Host.to_string().contains("localhost"));
        assert!(Refusal::Origin.to_string().contains("web pages"));
        assert!(Refusal::ClientHeader.to_string().contains(CLIENT_HEADER));
    }
}
