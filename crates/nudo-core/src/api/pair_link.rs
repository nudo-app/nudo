//! The link that carries a pairing to a device: `nudo://pair?server=<url>&code=<code>`.
//! It is what the QR of `nudo device add` encodes, and a contract with the Flutter app,
//! which scans it.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use super::normalize_pairing_code;

/// What goes before the query.
const PREFIX: &str = "nudo://pair?";

/// Every byte but the unreserved characters of RFC 3986.
const ENCODED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// A server and a pairing code for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairLink {
    /// The server's URL exactly as the client has it, already normalised: it is never
    /// rebuilt here.
    pub server: String,
    /// The code in its normalised form, without the hyphen.
    pub code: String,
}

impl PairLink {
    /// The link for `server` and `code`, which is normalised.
    pub fn new(server: &str, code: &str) -> Self {
        Self {
            server: server.to_string(),
            code: normalize_pairing_code(code),
        }
    }

    /// `nudo://pair?server=<percent-encoded url>&code=<code>`.
    pub fn to_uri(&self) -> String {
        format!(
            "{PREFIX}server={}&code={}",
            utf8_percent_encode(&self.server, ENCODED),
            utf8_percent_encode(&self.code, ENCODED)
        )
    }

    /// The link `uri` is, or `None` if it is not a pairing link: another scheme or host, a
    /// missing or empty `server` or `code`, or a broken percent escape. Other query keys
    /// are ignored, so that the app can add some without breaking older clients. The code
    /// is normalised.
    pub fn parse(uri: &str) -> Option<Self> {
        let query = uri.strip_prefix(PREFIX)?;
        let (mut server, mut code) = (None, None);
        for pair in query.split('&') {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let slot = match key {
                "server" => &mut server,
                "code" => &mut code,
                _ => continue,
            };
            // The first one counts, as with any other repeated key.
            if slot.is_none() {
                *slot = Some(decode(value)?);
            }
        }
        let code = normalize_pairing_code(&code?);
        let server = server?;
        (!server.is_empty() && !code.is_empty()).then_some(Self { server, code })
    }
}

/// `value` with its percent escapes decoded, or `None` if one is broken or the result is
/// not UTF-8. The `percent-encoding` crate leaves a broken escape as it is, which a link
/// must not.
fn decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut at = 0;
    while let Some(offset) = bytes[at..].iter().position(|b| *b == b'%') {
        let escape = bytes.get(at + offset + 1..at + offset + 3)?;
        if !escape.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        at += offset + 3;
    }
    percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .ok()
        .map(std::borrow::Cow::into_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_is_a_contract_with_the_app() {
        let link = PairLink::new("https://nudo.example/nudo", "abcd-efgh");
        assert_eq!(
            link.to_uri(),
            "nudo://pair?server=https%3A%2F%2Fnudo.example%2Fnudo&code=ABCDEFGH"
        );
    }

    #[test]
    fn it_round_trips_whatever_the_server_looks_like() {
        for server in [
            "https://host/nudo",
            "http://127.0.0.1:7777",
            "http://[::1]:7777",
            "https://host/100%25/a&b/c d/é/~x_y.z-w",
            "https://host/a?b#c",
            "https://host/a=b+c",
        ] {
            let link = PairLink::new(server, "ABCD-EFGH");
            let uri = link.to_uri();
            assert!(!uri[PREFIX.len()..].contains(['?', '#', ' ']), "{uri}");
            assert_eq!(PairLink::parse(&uri), Some(link), "{server}");
        }
    }

    #[test]
    fn parsing_normalises_the_code_and_ignores_other_keys() {
        let link =
            PairLink::parse("nudo://pair?x=1&code=abcd-efgh&server=http%3A%2F%2Fh&y").unwrap();
        assert_eq!(link.code, "ABCDEFGH");
        assert_eq!(link.server, "http://h");
        let first = PairLink::parse("nudo://pair?server=a&server=b&code=c").unwrap();
        assert_eq!(first.server, "a");
    }

    #[test]
    fn what_is_not_a_pairing_link_is_refused() {
        for uri in [
            "",
            "https://pair?server=a&code=b",
            "nudo://other?server=a&code=b",
            "nudo://pair/?server=a&code=b",
            "nudo://pair",
            "nudo://pair?server=a",
            "nudo://pair?code=b",
            "nudo://pair?server=&code=b",
            "nudo://pair?server=a&code=",
            "nudo://pair?server=a&code=-",
            "nudo://pair?server=a%zz&code=b",
            "nudo://pair?server=a%2&code=b",
            "nudo://pair?server=a%&code=b",
            "nudo://pair?server=%ff&code=b",
        ] {
            assert_eq!(PairLink::parse(uri), None, "{uri}");
        }
    }
}
