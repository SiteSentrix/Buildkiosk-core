//! Webhook delivery rules (slice 1 of the webhooks feature): how a payload is signed, when a failed delivery is
//! tried again, and when a webhook is switched off after repeated failures.
//!
//! This module is pure: no clock, no network, no storage. Registering webhooks, sending, the delivery log and
//! where the signing secret is kept come in later slices. Nothing here is wired into a route yet.

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Header that carries the signature, as `t=<unix seconds>,v1=<hex>`.
pub const SIGNATURE_HEADER: &str = "X-BuildKiosk-Signature";
/// Deliveries that fail this many times in a row switch the webhook off.
pub const MAX_CONSECUTIVE_FAILURES: u32 = 10;
/// Tries for one event: the first send plus retries.
pub const MAX_ATTEMPTS: u32 = 5;
/// Seconds to wait before retry number 1, 2, 3, 4 (after the first send fails).
const RETRY_DELAYS_S: [i64; 4] = [30, 300, 1800, 7200];
/// A signature older or newer than this many seconds is refused by `verify`.
pub const MAX_SKEW_S: i64 = 300;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn mac_of(secret: &[u8], timestamp: i64, body: &[u8]) -> Option<HmacSha256> {
    let mut m = HmacSha256::new_from_slice(secret).ok()?;
    m.update(timestamp.to_string().as_bytes());
    m.update(b".");
    m.update(body);
    Some(m)
}

/// The header value for `body` sent at `timestamp` (unix seconds). Empty when the secret is unusable.
pub fn signature_header(secret: &[u8], timestamp: i64, body: &[u8]) -> String {
    match mac_of(secret, timestamp, body) {
        Some(m) => format!("t={timestamp},v1={}", hex(&m.finalize().into_bytes())),
        None => String::new(),
    }
}

/// Checks a header value the way a receiver would: format, freshness (`now`, unix seconds) and a constant-time
/// signature comparison.
pub fn verify(secret: &[u8], header: &str, body: &[u8], now: i64) -> bool {
    let mut t = None;
    let mut v1 = None;
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => t = v.parse::<i64>().ok(),
            Some(("v1", v)) => v1 = Some(v),
            _ => {}
        }
    }
    let (Some(t), Some(v1)) = (t, v1) else { return false };
    if now.saturating_sub(t).abs() > MAX_SKEW_S || v1.len() % 2 != 0 {
        return false;
    }
    let raw: Option<Vec<u8>> = (0..v1.len()).step_by(2).map(|i| v1.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect();
    let Some(raw) = raw else { return false };
    mac_of(secret, t, body).is_some_and(|m| m.verify_slice(&raw).is_ok())
}

/// Seconds to wait before the next try, given how many tries have failed so far (1 = the first send failed).
/// `None` once the event is out of tries.
pub fn retry_delay_s(failed_attempts: u32) -> Option<i64> {
    if failed_attempts == 0 || failed_attempts >= MAX_ATTEMPTS {
        return None;
    }
    RETRY_DELAYS_S.get(failed_attempts as usize - 1).copied()
}

/// What happened to a webhook after an event's delivery finished (all tries used, or one succeeded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    pub consecutive_failures: u32,
    pub enabled: bool,
}

impl Health {
    pub const fn new() -> Self {
        Self { consecutive_failures: 0, enabled: true }
    }

    /// A delivery succeeded: the failure streak ends. A switched-off webhook stays off until someone turns it on.
    pub fn after_success(self) -> Self {
        Self { consecutive_failures: 0, ..self }
    }

    /// A delivery gave up: count it, and switch the webhook off at the limit.
    pub fn after_failure(self) -> Self {
        let n = self.consecutive_failures.saturating_add(1);
        Self { consecutive_failures: n, enabled: self.enabled && n < MAX_CONSECUTIVE_FAILURES }
    }
}

impl Default for Health {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"whsec_test_fake";
    const BODY: &[u8] = br#"{"event":"rfi.created","id":7}"#;

    #[test]
    fn signature_is_stable_and_depends_on_every_input() {
        let a = signature_header(SECRET, 1_700_000_000, BODY);
        assert!(a.starts_with("t=1700000000,v1="));
        assert_eq!(a, signature_header(SECRET, 1_700_000_000, BODY));
        assert_ne!(a, signature_header(b"other", 1_700_000_000, BODY));
        assert_ne!(a, signature_header(SECRET, 1_700_000_001, BODY));
        assert_ne!(a, signature_header(SECRET, 1_700_000_000, b"{}"));
    }

    #[test]
    fn a_fresh_signature_verifies_and_tampering_does_not() {
        let now = 1_700_000_000;
        let h = signature_header(SECRET, now, BODY);
        assert!(verify(SECRET, &h, BODY, now + 10));
        assert!(!verify(SECRET, &h, b"{\"event\":\"x\"}", now));
        assert!(!verify(b"wrong", &h, BODY, now));
        assert!(!verify(SECRET, &h.replace("v1=", "v1=0"), BODY, now));
    }

    #[test]
    fn old_or_future_signatures_and_junk_are_refused() {
        let now = 1_700_000_000;
        let h = signature_header(SECRET, now, BODY);
        assert!(!verify(SECRET, &h, BODY, now + MAX_SKEW_S + 1));
        assert!(!verify(SECRET, &h, BODY, now - MAX_SKEW_S - 1));
        for junk in ["", "t=1", "v1=ab", "t=x,v1=zz", "t=1700000000,v1=", "nonsense", "t=1700000000,v1=é"] {
            assert!(!verify(SECRET, junk, BODY, now), "{junk}");
        }
    }

    #[test]
    fn retries_back_off_then_stop() {
        assert_eq!(retry_delay_s(0), None);
        assert_eq!(retry_delay_s(1), Some(30));
        assert_eq!(retry_delay_s(2), Some(300));
        assert_eq!(retry_delay_s(3), Some(1800));
        assert_eq!(retry_delay_s(4), Some(7200));
        assert_eq!(retry_delay_s(MAX_ATTEMPTS), None);
        assert_eq!(retry_delay_s(u32::MAX), None);
    }

    #[test]
    fn repeated_failures_switch_a_webhook_off_and_success_resets_the_streak() {
        let mut h = Health::new();
        for _ in 0..MAX_CONSECUTIVE_FAILURES - 1 {
            h = h.after_failure();
            assert!(h.enabled);
        }
        assert!(h.after_success().consecutive_failures == 0 && h.after_success().enabled);
        h = h.after_failure();
        assert!(!h.enabled);
        assert_eq!(h.consecutive_failures, MAX_CONSECUTIVE_FAILURES);
        // A success does not turn a disabled webhook back on.
        assert!(!h.after_success().enabled);
        assert_eq!(Health::new().after_success(), Health::new());
    }
}
