#[cfg(target_os = "windows")]
use crate::lib::tock::observe_windows;

// use std::env::consts::OS;
pub fn observe() {
    #[cfg(target_os = "windows")]

    #[cfg(target_os = "windows")]
    observe_windows::observe();
    #[cfg(target_os = "linux")]
    observe_linux();
    #[cfg(target_os = "macos")]
    observe_macos();
    #[cfg(target_os = "android")]
    observe_android();
    #[cfg(target_os = "ios")]
    observe_ios();
}

fn observe_linux() {
    println!("Tock is running on Linux");
}

fn observe_macos() {
    println!("Tock is running on MacOS");
}

fn observe_android() {
    println!("Tock is running on Android");
}

fn observe_ios() {
    println!("Tock is running on iOS");
}
