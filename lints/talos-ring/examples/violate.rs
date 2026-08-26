//! A fixture that names a foreign adapter crate.

use talos_adapter_dummy::SystemClock;

fn main() {
    println!("violated with {}", std::any::type_name_of_val(&SystemClock));
}
