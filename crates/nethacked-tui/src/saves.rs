//! Save files: `<data dir>/save/<name>.ned`, the bytes the engine's `Save`
//! command hands back. The terminal only moves bytes; the engine reads them.

use std::io::{self, Stdout};
use std::path::{Path, PathBuf};

use nethacked_agent::{Answer, Prompt, PromptKind};

use crate::app::{ask_key, draw, read_key, show_messages, App};
use crate::bones_files;

/// `$XDG_DATA_HOME/nethacked`, else `~/.local/share/nethacked`.
pub(crate) fn data_dir() -> PathBuf {
    data_dir_from(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
}

fn data_dir_from(xdg: Option<std::ffi::OsString>, home: Option<std::ffi::OsString>) -> PathBuf {
    match xdg.filter(|v| !v.is_empty()) {
        Some(xdg) => PathBuf::from(xdg).join("nethacked"),
        None => PathBuf::from(home.unwrap_or_default())
            .join(".local/share")
            .join("nethacked"),
    }
}

/// The greeting, then the lines of the clock; between them C's question about the file of
/// a restored explore or debug game, which goes unless the answer is yes.
// C: unixmain.c main
pub(crate) fn greet(
    stdout: &mut Stdout,
    app: &mut App,
    mut greeting: Vec<String>,
    clock: Vec<String>,
) -> io::Result<()> {
    let kept = app.session.keep_save_question();
    let Some(text) = kept.filter(|_| app.save_file.exists()) else {
        greeting.extend(clock);
        return show_messages(stdout, app, &greeting);
    };
    show_messages(stdout, app, &greeting)?;
    if !app.message.is_empty() {
        let waiting = format!("{} {}", app.message, app.session.more_label());
        draw(stdout, app, &waiting)?;
        read_key(stdout)?;
        app.message.clear();
    }
    let prompt = Prompt {
        id: "keep_save".into(),
        text,
        kind: PromptKind::YesNo {
            choices: "yn".into(),
        },
    };
    if ask_key(stdout, app, &prompt)? != Answer::YesNo('y') {
        std::fs::remove_file(&app.save_file)?;
    }
    show_messages(stdout, app, &clock)
}

/// A hero's name as a file name: letters, digits and `-`, else `_`.
pub(crate) fn safe_name(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe.is_empty() {
        "hero".into()
    } else {
        safe
    }
}

/// The save file of the hero called `name` under `dir`.
pub(crate) fn save_path(dir: &Path, name: &str) -> PathBuf {
    dir.join("save").join(format!("{}.ned", safe_name(name)))
}

/// Whether a write failed for want of room, which fewer bones can give.
fn no_room(e: &io::Error) -> bool {
    use io::ErrorKind::{QuotaExceeded, StorageFull};
    matches!(e.kind(), StorageFull | QuotaExceeded)
}

/// [`write_save`] of a game, with room made for it: on a full disk bones are deleted, one at
/// a time, until it fits or none is left. No game is lost to them.
pub(crate) fn write_game(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().and_then(Path::parent);
    loop {
        match write_save(path, bytes) {
            Err(e) if no_room(&e) && dir.is_some_and(bones_files::make_room) => {}
            written => return written,
        }
    }
}

/// Write `bytes` to `path`, creating its directory. The bytes go to a file
/// beside it first, so a write that fails halfway leaves an older save whole.
pub(crate) fn write_save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let written = std::fs::write(&part, bytes).and_then(|()| std::fs::rename(&part, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    /// A save refused for another reason than a full disk costs no bones.
    #[test]
    fn only_a_full_disk_costs_bones() {
        let dir = std::env::temp_dir().join(format!("nh-tui-room-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bones = bones_files::folder(&dir).join("D0.3");
        write_save(&bones, b"head").unwrap();
        // a file lies where the folder of the saves should be
        std::fs::write(dir.join("save"), b"").unwrap();
        assert!(write_game(&save_path(&dir, "Ann"), b"game").is_err());
        assert!(bones.exists());
        assert!(no_room(&io::Error::from(io::ErrorKind::StorageFull)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn data_dir_prefers_xdg_then_home() {
        let d = data_dir_from(Some(OsString::from("/x")), Some(OsString::from("/h")));
        assert_eq!(d, PathBuf::from("/x/nethacked"));
        let d = data_dir_from(None, Some(OsString::from("/h")));
        assert_eq!(d, PathBuf::from("/h/.local/share/nethacked"));
        let d = data_dir_from(Some(OsString::new()), Some(OsString::from("/h")));
        assert_eq!(d, PathBuf::from("/h/.local/share/nethacked"));
    }

    #[test]
    fn save_path_is_safe_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("nh-tui-save-{}", std::process::id()));
        let p = save_path(&dir, "a/b c");
        assert_eq!(p, dir.join("save").join("a_b_c.ned"));
        assert_eq!(save_path(&dir, "").file_name().unwrap(), "hero.ned");
        write_save(&p, b"bytes").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"bytes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn engine_save_written_and_restored() {
        use nethacked_agent::{AgentSession, Answer, Command, Reply};
        let mut session = AgentSession::new(7).unwrap();
        let reply = session.command(Command::Save, &[Answer::YesNo('y')]);
        let Reply::Saved { bytes } = reply else {
            panic!("expected Saved");
        };
        let dir = std::env::temp_dir().join(format!("nh-tui-rt-{}", std::process::id()));
        let path = save_path(&dir, "hero");
        write_save(&path, &bytes).unwrap();
        let (_, greeting) = AgentSession::restore(&std::fs::read(&path).unwrap()).unwrap();
        assert!(!greeting.is_empty());
        let refused = AgentSession::restore(b"junk");
        assert!(refused.is_err_and(|m| !m.is_empty()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
