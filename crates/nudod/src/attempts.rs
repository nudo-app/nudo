//! The limit on failed attempts (ADR 0050): per client address and per surface, in memory.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::client_ip::Client;

/// Failures in a window that block the address on that surface.
const LIMIT: u32 = 10;
/// A window starts at the first failure and does not slide.
const WINDOW: Duration = Duration::from_mins(10);
/// Addresses kept; beyond it the oldest window makes room.
const MAX_ENTRIES: usize = 10_000;

/// What can be guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Surface {
    /// A bearer token that does not resolve (401 `unauthorized`).
    Bearer,
    /// A pairing code that is not valid (400 `invalid_code`).
    Pair,
}

impl Surface {
    const fn name(self) -> &'static str {
        match self {
            Self::Bearer => "bearer token",
            Self::Pair => "pairing code",
        }
    }
}

/// IPv4 addresses count each, IPv6 by /64: one subscriber holds a whole /64.
fn key(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from(u128::from(v6) & !u128::from(u64::MAX))),
        v4 @ IpAddr::V4(_) => v4,
    }
}

#[derive(Debug)]
struct Window {
    started: Instant,
    failures: u32,
}

impl Window {
    fn is_over(&self, now: Instant) -> bool {
        now.duration_since(self.started) >= WINDOW
    }
}

/// The failures of every address in its current window. Every method takes the time, so a
/// test can move it.
#[derive(Debug, Default)]
pub(crate) struct Attempts {
    windows: HashMap<(Surface, IpAddr), Window>,
}

impl Attempts {
    /// How long `ip` stays blocked on `surface`, if it is.
    pub(crate) fn blocked(
        &mut self,
        surface: Surface,
        ip: IpAddr,
        now: Instant,
    ) -> Option<Duration> {
        let slot = (surface, key(ip));
        let window = self.windows.get(&slot)?;
        if window.is_over(now) {
            self.windows.remove(&slot);
            return None;
        }
        (window.failures >= LIMIT)
            .then(|| WINDOW.saturating_sub(now.duration_since(window.started)))
    }

    /// Counts a failure and returns how many `ip` has in its window.
    pub(crate) fn record(&mut self, surface: Surface, ip: IpAddr, now: Instant) -> u32 {
        let slot = (surface, key(ip));
        if !self.windows.contains_key(&slot) && self.windows.len() >= MAX_ENTRIES {
            self.make_room(now);
        }
        let window = self.windows.entry(slot).or_insert(Window {
            started: now,
            failures: 0,
        });
        if window.is_over(now) {
            *window = Window {
                started: now,
                failures: 0,
            };
        }
        window.failures += 1;
        window.failures
    }

    fn make_room(&mut self, now: Instant) {
        self.windows.retain(|_, w| !w.is_over(now));
        if self.windows.len() >= MAX_ENTRIES
            && let Some(oldest) = self
                .windows
                .iter()
                .min_by_key(|(_, w)| w.started)
                .map(|(slot, _)| *slot)
        {
            self.windows.remove(&oldest);
        }
    }
}

impl AppState {
    /// How long the client is blocked on `surface`, if it is.
    pub(crate) fn blocked(&self, surface: Surface, client: &Client) -> Option<Duration> {
        self.attempts().blocked(surface, client.ip, Instant::now())
    }

    /// Counts a failed attempt and logs it: a `warn` for the first of the window and for the
    /// one that blocks, `debug` for the rest. `what` says which request and why; never put
    /// the token or the code in it.
    pub(crate) fn note_failure(&self, surface: Surface, client: &Client, what: &str) {
        let count = self.attempts().record(surface, client.ip, Instant::now());
        let ip = client.ip;
        let name = surface.name();
        if count == LIMIT {
            tracing::warn!(
                "{ip} failed {LIMIT} times with a {name} ({what}): blocked for up to {} minutes",
                WINDOW.as_secs() / 60
            );
        } else if count == 1 {
            let blind = if client.blind_proxy {
                "; the request came from a trusted proxy without X-Forwarded-For, so every \
                 client behind it counts as one"
            } else {
                ""
            };
            tracing::warn!("{ip} failed with a {name} ({what}){blind}");
        } else {
            tracing::debug!("{ip} failed with a {name} ({what}), {count} in this window");
        }
    }

    fn attempts(&self) -> std::sync::MutexGuard<'_, Attempts> {
        self.attempts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    fn fail(attempts: &mut Attempts, surface: Surface, who: &str, times: u32, now: Instant) {
        for _ in 0..times {
            attempts.record(surface, ip(who), now);
        }
    }

    #[test]
    fn ten_failures_block_until_the_window_ends() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fail(&mut attempts, Surface::Pair, "192.0.2.1", 9, start);
        assert_eq!(
            attempts.blocked(Surface::Pair, ip("192.0.2.1"), start),
            None
        );
        attempts.record(Surface::Pair, ip("192.0.2.1"), start);
        let later = start + Duration::from_mins(4);
        assert_eq!(
            attempts.blocked(Surface::Pair, ip("192.0.2.1"), later),
            Some(Duration::from_mins(6))
        );
        let over = start + WINDOW;
        assert_eq!(attempts.blocked(Surface::Pair, ip("192.0.2.1"), over), None);
        assert_eq!(attempts.record(Surface::Pair, ip("192.0.2.1"), over), 1);
    }

    #[test]
    fn the_window_is_fixed_and_the_surfaces_and_addresses_are_apart() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fail(&mut attempts, Surface::Bearer, "192.0.2.1", 5, start);
        // A late failure does not extend the window.
        let late = start + Duration::from_mins(9);
        fail(&mut attempts, Surface::Bearer, "192.0.2.1", 5, late);
        assert_eq!(
            attempts.blocked(Surface::Bearer, ip("192.0.2.1"), late),
            Some(Duration::from_mins(1))
        );
        assert_eq!(attempts.blocked(Surface::Pair, ip("192.0.2.1"), late), None);
        assert_eq!(
            attempts.blocked(Surface::Bearer, ip("192.0.2.2"), late),
            None
        );
    }

    #[test]
    fn an_ipv6_address_counts_with_the_rest_of_its_64() {
        let mut attempts = Attempts::default();
        let now = Instant::now();
        for host in 0..10 {
            attempts.record(Surface::Pair, ip(&format!("2001:db8:1:2::{host:x}")), now);
        }
        let same = ip("2001:db8:1:2:ffff::1");
        assert!(attempts.blocked(Surface::Pair, same, now).is_some());
        let other = ip("2001:db8:1:3::1");
        assert!(attempts.blocked(Surface::Pair, other, now).is_none());
        // An IPv4-mapped address is the IPv4 one.
        fail(&mut attempts, Surface::Pair, "192.0.2.9", 10, now);
        let mapped = ip("::ffff:192.0.2.9");
        assert!(attempts.blocked(Surface::Pair, mapped, now).is_some());
    }

    #[test]
    fn the_map_has_a_maximum_size() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        for n in 0..MAX_ENTRIES {
            let who = IpAddr::from(std::net::Ipv4Addr::from(u32::try_from(n).unwrap()));
            attempts.record(Surface::Pair, who, start);
        }
        assert_eq!(attempts.windows.len(), MAX_ENTRIES);
        let later = start + Duration::from_secs(1);
        attempts.record(Surface::Pair, ip("203.0.113.1"), later);
        assert_eq!(attempts.windows.len(), MAX_ENTRIES, "the oldest made room");
        let after = start + WINDOW;
        attempts.record(Surface::Pair, ip("203.0.113.2"), after);
        assert_eq!(
            attempts.windows.len(),
            2,
            "the finished windows were pruned"
        );
    }
}
