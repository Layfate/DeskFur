//! Linux platform layer for DeskFur: an X11 ARGB window (X11 sessions, and Wayland through
//! XWayland), XInput2 raw input or evdev on Wayland, DeskFur's own popup menu, desktop
//! dialogs through zenity/kdialog, and MPRIS Now Playing.

#[cfg(target_os = "linux")]
mod app;
#[cfg(target_os = "linux")]
mod evdev;
#[cfg(target_os = "linux")]
mod instance;
#[cfg(target_os = "linux")]
mod menu;
#[cfg(target_os = "linux")]
mod mpris;
#[cfg(target_os = "linux")]
mod shell;
#[cfg(target_os = "linux")]
mod text;

/// Runs the app until the user quits. Returns the process exit code.
#[cfg(target_os = "linux")]
pub fn run() -> i32 {
    app::run()
}
