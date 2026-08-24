// A core crate reaching ambient state: both lines must be flagged.
fn main() {
    let _ = std::time::SystemTime::now();
    let home = std::env::var("HOME");
    let _ = home;
}
