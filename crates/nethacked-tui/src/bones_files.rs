//! The bones beside the options: `<data dir>/bones/<bonesid>`, one file for a level (C's
//! bones files). The terminal only moves them; the engine reads and makes them.

use std::path::{Path, PathBuf};

use nethacked_agent::{AgentSession, BonesChange};

use crate::saves::write_save;

/// The folder of the bones under the data directory `dir`.
pub(crate) fn folder(dir: &Path) -> PathBuf {
    dir.join("bones")
}

/// Whether `id` is a `bonesid`, and so a plain file name: no path, no part of a write.
// C: files.c set_bonesfile_name
fn is_bonesid(id: &str) -> bool {
    let plain = id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.');
    let part = id.ends_with(".part");
    plain && !part && id.contains('.') && !id.starts_with('.')
}

/// Gives `session` every bones file of `dir`. One that cannot be read as text is left.
pub(crate) fn give(session: &mut AgentSession, dir: &Path) {
    let Ok(entries) = std::fs::read_dir(folder(dir)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(id) = name.to_str().filter(|id| is_bonesid(id)) else {
            continue;
        };
        if let Ok(file) = std::fs::read_to_string(entry.path()) {
            session.give_bones(id, &file);
        }
    }
}

/// Deletes the bones the game took and writes those it made. A file that cannot be
/// written is no bones, as in C: the game goes on.
pub(crate) fn keep(session: &mut AgentSession, dir: &Path) {
    for BonesChange { bonesid, file } in session.bones_changes() {
        if !is_bonesid(&bonesid) {
            continue;
        }
        let path = folder(dir).join(bonesid);
        match file {
            Some(file) => drop(write_save(&path, file.as_bytes())),
            None => drop(std::fs::remove_file(path)),
        }
    }
}

/// Deletes the largest bones file of `dir`, to make room for a save; false when there is
/// none.
pub(crate) fn make_room(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder(dir)) else {
        return false;
    };
    let sized = entries
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.len(), e.path())));
    let largest = sized.max();
    largest.is_some_and(|(_, path)| std::fs::remove_file(path).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bones_are_given_kept_and_deleted() {
        let dir = std::env::temp_dir().join(format!("nh-tui-bones-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_save(&folder(&dir).join("D0.3"), b"head\nbody").unwrap();
        write_save(&folder(&dir).join("note"), b"not bones").unwrap();
        let mut session = AgentSession::new(3).unwrap();
        give(&mut session, &dir);
        assert_eq!(session.world().bones_file("D0.3"), Some("head\nbody"));
        assert_eq!(session.world().bones_files().count(), 1);
        session.world_mut().take_bones("D0.3", &mut Vec::new());
        keep(&mut session, &dir);
        assert!(!folder(&dir).join("D0.3").exists());
        assert!(make_room(&dir) && !make_room(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
