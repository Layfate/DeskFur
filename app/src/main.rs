//! DeskFur: a tiny desktop pet that mirrors your keyboard and mouse.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    std::process::exit(deskfur_windows::run());
}

#[cfg(target_os = "linux")]
fn main() {
    std::process::exit(deskfur_linux::run());
}

#[cfg(target_os = "macos")]
fn main() {
    std::process::exit(deskfur_macos::run());
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn main() {
    let _ = deskfur_core::skin::corgi();
    eprintln!("DeskFur runs on Windows, macOS and Linux.");
    std::process::exit(1);
}
