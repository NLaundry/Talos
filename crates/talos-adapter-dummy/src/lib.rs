//! A stand-in adapter: exists so dependency-direction enforcement has a real
//! edge to police (architecture.foundational-workspace: non-vacuous ring).
//! Dies when a real adapter arrives — but some adapter must always exist.

use std::time::{SystemTime, UNIX_EPOCH};

use talos_core::Clock;

/// The one place ambient time is allowed to appear: outside core.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_millis(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| {
                u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
            })
    }
}
