//! Start-at-login support through the XDG autostart specification.
//!
//! The Linux packages ship a system-wide entry in `/etc/xdg/autostart`. The
//! settings window controls a per-user entry in `~/.config/autostart` with the
//! same file name: a full entry enables autostart (this also works for an
//! AppImage, which has no system entry) and an entry with `Hidden=true`
//! disables it, overriding the system one. Nothing here needs elevated rights.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// File name shared by the system and the per-user autostart entry.
pub const ENTRY_NAME: &str = "io.github.mamsmdev.TypeFix.desktop";

fn config_home() -> Option<PathBuf> {
    match env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")),
    }
}

fn user_entry_path() -> Option<PathBuf> {
    config_home().map(|dir| dir.join("autostart").join(ENTRY_NAME))
}

fn system_entry_exists() -> bool {
    let dirs = env::var("XDG_CONFIG_DIRS").unwrap_or_default();
    let dirs = if dirs.is_empty() { "/etc/xdg".to_owned() } else { dirs };
    dirs.split(':')
        .filter(|dir| !dir.is_empty())
        .any(|dir| Path::new(dir).join("autostart").join(ENTRY_NAME).is_file())
}

/// Quotes one argument for the `Exec` key (desktop entry specification).
pub fn quote_exec(argument: &str) -> String {
    let mut quoted = String::from("\"");
    for ch in argument.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(ch);
            }
            '%' => quoted.push_str("%%"),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// The command that starts this installation in the background: the AppImage
/// file when running from one (its mount point changes on every run),
/// otherwise the current executable.
pub fn exec_command() -> String {
    let program = env::var("APPIMAGE")
        .ok()
        .filter(|path| !path.is_empty())
        .or_else(|| env::current_exe().ok().map(|path| path.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "typefix-gui".to_owned());
    format!("{} --background", quote_exec(&program))
}

/// Text of an enabled autostart entry.
pub fn entry_text(exec: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=TypeFix\n\
         Comment=Convert text between English and Persian keyboard layouts\n\
         Exec={exec}\n\
         Icon=typefix\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n\
         X-GNOME-Autostart-Delay=3\n\
         X-KDE-autostart-after=panel\n"
    )
}

const DISABLED_ENTRY: &str = "[Desktop Entry]\nType=Application\nName=TypeFix\nHidden=true\n";

fn entry_is_enabled(text: &str) -> bool {
    let hidden = text.lines().any(|line| {
        let line = line.trim();
        line.eq_ignore_ascii_case("Hidden=true") || line.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false")
    });
    !hidden && text.lines().any(|line| line.trim_start().starts_with("Exec="))
}

/// Whether TypeFix starts at login for the current user.
pub fn is_enabled() -> bool {
    if let Some(path) = user_entry_path() {
        if let Ok(text) = fs::read_to_string(&path) {
            return entry_is_enabled(&text);
        }
    }
    system_entry_exists()
}

/// Enables or disables start at login for the current user.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let path = user_entry_path().ok_or("cannot find the home directory for the autostart entry")?;
    let dir = path.parent().ok_or("invalid autostart path")?;
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let text = if enabled { entry_text(&exec_command()) } else { DISABLED_ENTRY.to_owned() };
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_special_characters() {
        assert_eq!(quote_exec("/opt/My App/typefix"), "\"/opt/My App/typefix\"");
        assert_eq!(quote_exec("a\"b$c`d\\e%f"), "\"a\\\"b\\$c\\`d\\\\e%%f\"");
    }

    #[test]
    fn entry_round_trip() {
        let enabled = entry_text("\"/usr/bin/typefix-gui\" --background");
        assert!(entry_is_enabled(&enabled));
        assert!(enabled.contains("Exec=\"/usr/bin/typefix-gui\" --background"));
        assert!(!entry_is_enabled(DISABLED_ENTRY));
    }

    #[test]
    fn hidden_or_disabled_entries_are_off() {
        assert!(!entry_is_enabled("[Desktop Entry]\nExec=x\nHidden=true\n"));
        assert!(!entry_is_enabled("[Desktop Entry]\nExec=x\nX-GNOME-Autostart-enabled=false\n"));
        assert!(!entry_is_enabled("[Desktop Entry]\nName=x\n"));
    }
}
