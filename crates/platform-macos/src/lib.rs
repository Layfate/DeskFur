//! macOS platform layer for DeskFur: a borderless, non-activating floating panel, a menu
//! bar icon with the settings menu, a listen-only event tap (Input Monitoring) and Now
//! Playing for Spotify and Apple Music.

#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod music;
#[cfg(target_os = "macos")]
mod shell;
#[cfg(target_os = "macos")]
mod tap;

/// Runs the app until the user quits. Returns the process exit code.
#[cfg(target_os = "macos")]
pub fn run() -> i32 {
    app::run()
}
