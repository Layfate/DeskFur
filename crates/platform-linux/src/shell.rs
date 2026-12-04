//! Small dialogs, opening links and folders, and start-at-login, done the way every Linux
//! desktop understands: `zenity` (GNOME and most others), `kdialog` (KDE) or `xmessage`,
//! `xdg-open`, and an XDG autostart entry.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Starts `cmd` without waiting for it; a thread reaps it so no zombie is left.
fn spawn_detached(cmd: &mut Command) -> bool {
    match cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(_) => false,
    }
}

/// Runs `cmd` to completion: `Some(success, stdout)`, or `None` if it is not installed.
fn run(cmd: &mut Command) -> Option<(bool, String)> {
    let out = cmd.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    Some((out.status.success(), String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string()))
}

/// zenity reads Pango markup.
fn escape_markup(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Shows a message without blocking. Falls back to the terminal if no dialog tool exists.
pub fn message(title: &str, text: &str, warning: bool) {
    let kind = if warning { "--warning" } else { "--info" };
    let shown = spawn_detached(Command::new("zenity").args([kind, "--width=380", "--title", title, "--text", &escape_markup(text)]))
        || spawn_detached(Command::new("kdialog").args([if warning { "--sorry" } else { "--msgbox" }, text, "--title", title]))
        || spawn_detached(Command::new("xmessage").args(["-center", "-title", title, &format!("{title}\n\n{text}")]))
        || spawn_detached(Command::new("notify-send").args(["--app-name=DeskFur", title, text]));
    if !shown {
        eprintln!("{title}: {text}");
    }
}

/// Asks a yes/no question and waits for the answer (call it from a worker thread).
pub fn ask(title: &str, text: &str) -> bool {
    if let Some((yes, _)) = run(Command::new("zenity").args(["--question", "--width=380", "--title", title, "--text", &escape_markup(text)])) {
        return yes;
    }
    if let Some((yes, _)) = run(Command::new("kdialog").args(["--yesno", text, "--title", title])) {
        return yes;
    }
    if let Some((yes, _)) = run(Command::new("xmessage").args(["-center", "-buttons", "Yes:0,No:1", "-default", "Yes", &format!("{title}\n\n{text}")])) {
        return yes;
    }
    false
}

/// Result of the skin file picker.
pub enum Picked {
    File(PathBuf),
    Cancelled,
    /// Neither zenity nor kdialog is installed.
    NoPicker,
}

/// Lets the user choose a `.toml` skin file (blocking; call it from a worker thread).
pub fn pick_skin_file() -> Picked {
    let zenity = run(Command::new("zenity").args([
        "--file-selection",
        "--title",
        "Import a DeskFur skin",
        "--file-filter",
        "DeskFur skins (*.toml) | *.toml",
    ]));
    let result = zenity.or_else(|| run(Command::new("kdialog").args(["--getopenfilename", ".", "DeskFur skins (*.toml)", "--title", "Import a DeskFur skin"])));
    match result {
        Some((true, path)) if !path.is_empty() => Picked::File(PathBuf::from(path)),
        Some(_) => Picked::Cancelled,
        None => Picked::NoPicker,
    }
}

/// Opens a link or folder with the desktop's default app.
pub fn open(target: &str) {
    if !spawn_detached(Command::new("xdg-open").arg(target)) && !spawn_detached(Command::new("gio").args(["open", target])) {
        message("DeskFur", &format!("Could not open {target}"), true);
    }
}

pub fn open_path(p: &Path) {
    open(&p.to_string_lossy());
}

// ---- start at login --------------------------------------------------------------------------

fn autostart_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart/deskfur.desktop"))
}

pub fn autostart_enabled() -> bool {
    autostart_file().is_some_and(|p| std::fs::read_to_string(p).is_ok_and(|t| !t.contains("Hidden=true")))
}

/// Quotes a path for a desktop entry's `Exec=` line.
fn exec_quote(p: &str) -> String {
    if p.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c)) {
        p.to_string()
    } else {
        format!("\"{}\"", p.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace('`', "\\`"))
    }
}

pub fn set_autostart(on: bool) -> bool {
    let Some(file) = autostart_file() else { return false };
    if !on {
        return match std::fs::remove_file(&file) {
            Ok(()) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        };
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=DeskFur\nComment=A tiny pet that types along with you\nExec={}\nIcon=deskfur\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exec_quote(&exe.to_string_lossy())
    );
    file.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&file, entry).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_paths_are_quoted_when_needed() {
        assert_eq!(exec_quote("/usr/bin/deskfur"), "/usr/bin/deskfur");
        assert_eq!(exec_quote("/home/a b/DeskFur"), "\"/home/a b/DeskFur\"");
        assert_eq!(exec_quote("/x/$y"), "\"/x/\\$y\"");
    }

    #[test]
    fn markup_is_escaped() {
        assert_eq!(escape_markup("a <b> & c"), "a &lt;b&gt; &amp; c");
    }
}
