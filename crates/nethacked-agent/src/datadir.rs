//! The data folder of the programs on the player's machine: the terminal's saves, record and
//! bones, the installed rule packs and the games of the MCP server.

use std::ffi::OsString;
use std::path::PathBuf;

mod bones;
mod files;
mod record;

pub use bones::{
    folder as bones_folder, keep as keep_bones, make_room, sync as sync_bones, BonesGiven,
};
pub use files::{safe_name, write_game, write_whole};
pub use record::{
    append_xlog, keep_end, read_record, record_path, scores_dir, scores_dir_of, set_end_context,
    set_end_context_at, update_record,
};

/// [`data_dir`] as a function of the variables `var` gives, on Windows or elsewhere.
pub fn data_dir_from(windows: bool, var: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let set = |name| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(xdg) = set("XDG_DATA_HOME") {
        return xdg.join("nethacked");
    }
    if windows {
        if let Some(local) = set("LOCALAPPDATA") {
            return local.join("nethacked");
        }
    }
    let home = set(if windows { "USERPROFILE" } else { "HOME" });
    home.unwrap_or_default()
        .join(".local/share")
        .join("nethacked")
}

/// `$XDG_DATA_HOME/nethacked`; else, on Windows, `%LOCALAPPDATA%\nethacked`, and elsewhere
/// (or without it) `.local/share/nethacked` in the user's folder.
pub fn data_dir() -> PathBuf {
    data_dir_from(cfg!(windows), |name| std::env::var_os(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(windows: bool, vars: &[(&str, &str)]) -> PathBuf {
        data_dir_from(windows, |name| {
            let found = vars.iter().find(|(n, _)| *n == name);
            found.map(|(_, v)| OsString::from(v))
        })
    }

    #[test]
    fn data_dir_prefers_xdg_then_home() {
        let both = [("XDG_DATA_HOME", "/x"), ("HOME", "/h")];
        assert_eq!(of(false, &both), PathBuf::from("/x/nethacked"));
        let home = PathBuf::from("/h/.local/share/nethacked");
        assert_eq!(of(false, &[("HOME", "/h")]), home);
        assert_eq!(of(false, &[("XDG_DATA_HOME", ""), ("HOME", "/h")]), home);
        // the variables of Windows say nothing elsewhere
        let windows = [
            ("LOCALAPPDATA", "/l"),
            ("USERPROFILE", "/u"),
            ("HOME", "/h"),
        ];
        assert_eq!(of(false, &windows), home);
    }

    #[test]
    fn data_dir_on_windows_takes_the_local_app_data_then_the_profile() {
        let vars = [
            ("XDG_DATA_HOME", "x"),
            ("LOCALAPPDATA", "l"),
            ("USERPROFILE", "u"),
            ("HOME", "h"),
        ];
        assert_eq!(of(true, &vars), PathBuf::from("x").join("nethacked"));
        assert_eq!(of(true, &vars[1..]), PathBuf::from("l").join("nethacked"));
        let profile = PathBuf::from("u").join(".local/share").join("nethacked");
        assert_eq!(of(true, &vars[2..]), profile);
    }
}
