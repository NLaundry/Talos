// Ambient effects enter through injected ports only; nothing to flag.
trait Clock {
    fn now_millis(&self) -> u64;
}

fn elapsed(start: u64, clock: &dyn Clock) -> u64 {
    clock.now_millis().saturating_sub(start)
}

fn main() {
    struct Fixed;
    impl Clock for Fixed {
        fn now_millis(&self) -> u64 {
            42
        }
    }
    assert_eq!(elapsed(40, &Fixed), 2);
}

