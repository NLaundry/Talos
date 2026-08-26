//! Talos core: ports live here; nothing ambient crosses this boundary.

/// Time enters core only through this port (architecture.hexagonal-core:
/// no ambient effects). Adapters implement it with real clocks;
/// tests implement it with fakes.
pub trait Clock {
    /// Returns the current time as milliseconds from the Unix epoch.
    fn now_millis(&self) -> u64;
}

/// Greets a caller. Deliberately trivial: this crate exists so structural
/// enforcement has something real to police from the first commit.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Milliseconds elapsed since `start`, measured through an injected clock —
/// never through ambient time.
pub fn elapsed_millis(start: u64, clock: &dyn Clock) -> u64 {
    clock.now_millis().saturating_sub(start)
}
