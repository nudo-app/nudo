//! The limit on failed attempts (ADR 0050): per client address and per surface, in memory.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::client_ip::Client;

/// Failures in a window that block the address on that surface.
const LIMIT: u32 = 10;
/// A window starts at the first failure and does not slide.
const WINDOW: Duration = Duration::from_mins(10);
/// Addresses kept; beyond it the windows that do not block are evicted first, the oldest
/// of them.
const MAX_ENTRIES: usize = 10_000;
/// Windows evicted at once when the map is full, so the O(n) scan is paid once per batch.
const EVICT_BATCH: usize = MAX_ENTRIES / 10;

/// What a request refused only because of attempts in progress is told to wait.
const IN_FLIGHT_WAIT: Duration = Duration::from_secs(1);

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

    fn is_blocking(&self) -> bool {
        self.failures >= LIMIT
    }
}

/// The failures of every address in its current window. Every method takes the time, so a
/// test can move it.
#[derive(Debug, Default)]
pub(crate) struct Attempts {
    windows: HashMap<(Surface, IpAddr), Window>,
    /// Attempts reserved and not yet settled. Apart from `windows` so that evicting or ending
    /// a window never forgets one.
    in_flight: HashMap<(Surface, IpAddr), u32>,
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
        window
            .is_blocking()
            .then(|| WINDOW.saturating_sub(now.duration_since(window.started)))
    }

    /// Reserves an attempt: refused when the failures of the live window plus the attempts in
    /// flight already reach the limit, with how long to wait. A reservation is not a failure;
    /// [`Attempts::release`] gives it back.
    pub(crate) fn reserve(
        &mut self,
        surface: Surface,
        ip: IpAddr,
        now: Instant,
    ) -> Result<(), Duration> {
        let slot = (surface, key(ip));
        let (failures, remaining) = match self.windows.get(&slot) {
            Some(window) if !window.is_over(now) => (
                window.failures,
                WINDOW.saturating_sub(now.duration_since(window.started)),
            ),
            _ => (0, Duration::ZERO),
        };
        let in_flight = self.in_flight.get(&slot).copied().unwrap_or(0);
        if failures >= LIMIT {
            return Err(remaining);
        }
        if failures + in_flight >= LIMIT {
            return Err(IN_FLIGHT_WAIT);
        }
        *self.in_flight.entry(slot).or_insert(0) += 1;
        Ok(())
    }

    /// Gives back an attempt reserved with [`Attempts::reserve`].
    pub(crate) fn release(&mut self, surface: Surface, ip: IpAddr) {
        let slot = (surface, key(ip));
        if let Some(count) = self.in_flight.get_mut(&slot) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.in_flight.remove(&slot);
            }
        }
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

    /// Drops the finished windows and, if the map is still full, a batch of the oldest ones:
    /// those that do not block go first, so filling the map cannot lift a block.
    fn make_room(&mut self, now: Instant) {
        self.windows.retain(|_, w| !w.is_over(now));
        if self.windows.len() < MAX_ENTRIES {
            return;
        }
        let mut order: Vec<_> = self
            .windows
            .iter()
            .map(|(slot, w)| ((w.is_blocking(), w.started), *slot))
            .collect();
        let batch = EVICT_BATCH.min(order.len());
        order.select_nth_unstable_by_key(batch - 1, |(rank, _)| *rank);
        for (_, slot) in &order[..batch] {
            self.windows.remove(slot);
        }
    }
}

/// An attempt reserved with [`AppState::reserve_attempt`]; it is given back on drop, even if
/// the connection is cut.
#[derive(Debug)]
pub(crate) struct AttemptPermit {
    attempts: Arc<Mutex<Attempts>>,
    surface: Surface,
    ip: IpAddr,
}

impl Drop for AttemptPermit {
    fn drop(&mut self) {
        self.attempts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .release(self.surface, self.ip);
    }
}

impl AppState {
    /// Reserves an attempt of the client on `surface`, or says how long it must wait. A
    /// failure recorded with [`AppState::note_failure`] while the permit is alive is counted
    /// once, not twice.
    pub(crate) fn reserve_attempt(
        &self,
        surface: Surface,
        client: &Client,
    ) -> Result<AttemptPermit, Duration> {
        self.attempts()
            .reserve(surface, client.ip, Instant::now())?;
        Ok(AttemptPermit {
            attempts: Arc::clone(&self.attempts),
            surface,
            ip: client.ip,
        })
    }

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
    fn attempts_in_flight_count_toward_the_limit() {
        let mut attempts = Attempts::default();
        let now = Instant::now();
        let who = ip("192.0.2.1");
        fail(&mut attempts, Surface::Pair, "192.0.2.1", 9, now);
        assert_eq!(attempts.reserve(Surface::Pair, who, now), Ok(()));
        assert_eq!(
            attempts.reserve(Surface::Pair, who, now),
            Err(IN_FLIGHT_WAIT)
        );
        attempts.release(Surface::Pair, who);
        assert_eq!(attempts.reserve(Surface::Pair, who, now), Ok(()));
        // A window that blocks by itself says what remains of it.
        attempts.record(Surface::Pair, who, now);
        let later = now + Duration::from_mins(4);
        assert_eq!(
            attempts.reserve(Surface::Pair, who, later),
            Err(Duration::from_mins(6))
        );
        // Once it is over, only the attempts in flight count.
        assert_eq!(attempts.reserve(Surface::Pair, who, now + WINDOW), Ok(()));
    }

    #[test]
    fn a_released_attempt_leaves_nothing() {
        let mut attempts = Attempts::default();
        let now = Instant::now();
        let who = ip("192.0.2.1");
        attempts.reserve(Surface::Pair, who, now).unwrap();
        attempts.release(Surface::Pair, who);
        attempts.release(Surface::Pair, who);
        assert!(attempts.in_flight.is_empty());
        assert_eq!(attempts.blocked(Surface::Pair, who, now), None);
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
        assert_eq!(
            attempts.windows.len(),
            MAX_ENTRIES - EVICT_BATCH + 1,
            "a batch made room"
        );
    }

    #[test]
    fn a_full_map_prunes_the_finished_windows_first() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fill(&mut attempts, 1, MAX_ENTRIES, start);
        attempts.record(Surface::Pair, ip("203.0.113.2"), start + WINDOW);
        assert_eq!(
            attempts.windows.len(),
            1,
            "the finished windows were pruned"
        );
    }

    fn fill(attempts: &mut Attempts, failures: u32, count: usize, now: Instant) {
        for n in 0..count {
            let who = IpAddr::from(std::net::Ipv4Addr::from(u32::try_from(n).unwrap() + 100));
            fail(attempts, Surface::Pair, &who.to_string(), failures, now);
        }
    }

    #[test]
    fn a_full_map_keeps_the_blocked_windows() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fail(&mut attempts, Surface::Pair, "192.0.2.1", LIMIT, start);
        let later = start + Duration::from_secs(1);
        fill(&mut attempts, 1, MAX_ENTRIES - 1, later);
        assert_eq!(attempts.windows.len(), MAX_ENTRIES);
        attempts.record(Surface::Pair, ip("203.0.113.1"), later);
        assert!(
            attempts
                .blocked(Surface::Pair, ip("192.0.2.1"), later)
                .is_some()
        );
    }

    #[test]
    fn a_full_map_evicts_a_batch_at_once() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fill(&mut attempts, 1, MAX_ENTRIES, start);
        attempts.record(Surface::Pair, ip("203.0.113.1"), start);
        assert_eq!(attempts.windows.len(), MAX_ENTRIES - EVICT_BATCH + 1);
    }

    #[test]
    fn a_map_full_of_blocked_windows_still_makes_room() {
        let mut attempts = Attempts::default();
        let start = Instant::now();
        fill(&mut attempts, LIMIT, MAX_ENTRIES, start);
        attempts.record(Surface::Pair, ip("203.0.113.1"), start);
        assert_eq!(attempts.windows.len(), MAX_ENTRIES - EVICT_BATCH + 1);
        assert_eq!(attempts.record(Surface::Pair, ip("203.0.113.1"), start), 2);
    }
}
