//! The bones of the data folder: `<data dir>/bones/<ruleset>/<bonesid>`, one file for a
//! level (C's bones files). A program only moves them; the engine reads and makes them.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::{AgentSession, BonesChange};

/// The folder of the bones under the data directory `dir`.
pub fn folder(dir: &Path) -> PathBuf {
    dir.join("bones")
}

/// Whether `id` is a `bonesid`, and so a plain file name: no path, no part of a write.
// C: files.c set_bonesfile_name
fn is_bonesid(id: &str) -> bool {
    let plain = id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.');
    let part = id.ends_with(".part");
    plain && !part && id.contains('.') && !id.starts_with('.')
}

/// The first line of the file at `path`, its header, without the rest being read.
fn first_line(path: &Path) -> Option<String> {
    let mut line = String::new();
    let file = std::fs::File::open(path).ok()?;
    BufReader::new(file).read_line(&mut line).ok()?;
    if line.ends_with('\n') {
        line.pop();
    }
    Some(line)
}

/// The `bonesid` and first line of every bones file under `folder`. One that cannot be
/// read as text is left.
fn headers(folder: &Path) -> BTreeMap<String, String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let read = |entry: std::fs::DirEntry| {
        let id = entry.file_name().into_string().ok();
        let id = id.filter(|id| is_bonesid(id))?;
        Some((id, first_line(&entry.path())?))
    };
    entries.filter_map(read).collect()
}

/// What [`sync`] gave a game: each file by `bonesid`, or `None` where another game took it.
pub type BonesGiven = Vec<(String, Option<String>)>;

/// Keeps what the game made and took, then brings it level with the folder: another game
/// may have taken a file or made one. It runs before every command, for C opens a bones
/// file when the level is made (bones.c getbones). What it gave is told, for a recording.
// decided: two games that reach one level within one command can both load its bones
pub fn sync(session: &mut AgentSession, dir: &Path) -> BonesGiven {
    keep(session, dir);
    let mut given = BonesGiven::new();
    let folder = folder(dir).join(session.bones_ruleset());
    let found = headers(&folder);
    for id in session.held_bones() {
        if !found.contains_key(&id) {
            session.sync_bones(&id, None);
            given.push((id, None));
        }
    }
    // only a new file, or one with another first line, is read whole
    for (id, first) in &found {
        if session.holds_bones(id, first) {
            continue;
        }
        if let Ok(file) = std::fs::read_to_string(folder.join(id)) {
            session.sync_bones(id, Some(&file));
            given.push((id.clone(), Some(file)));
        }
    }
    given
}

/// Writes `file` where no file is, whole or not at all.
// C: bones.c savebones makes none where bones lie
fn write_new(path: &Path, file: &str) -> std::io::Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(parent)?;
    let part = path.with_extension(format!("{}.part", std::process::id()));
    let written = std::fs::File::create(&part).and_then(|mut f| f.write_all(file.as_bytes()));
    let linked = written.and_then(|()| std::fs::hard_link(&part, path));
    let _ = std::fs::remove_file(&part);
    linked
}

/// Deletes the file at `path` if its first line is `header`: another is another game's.
// C: files.c delete_bonesfile
fn delete_taken(path: &Path, header: &str) {
    if first_line(path).is_some_and(|first| first == header) {
        let _ = std::fs::remove_file(path);
    }
}

/// Deletes the bones the game took and writes those it made. A file that cannot be
/// written is no bones, as in C: the game goes on.
pub fn keep(session: &mut AgentSession, dir: &Path) {
    let folder = folder(dir).join(session.bones_ruleset());
    for change in session.bones_changes() {
        let BonesChange {
            bonesid,
            file,
            header,
        } = change;
        if !is_bonesid(&bonesid) {
            continue;
        }
        let path = folder.join(bonesid);
        match file {
            Some(file) => drop(write_new(&path, &file)),
            None => delete_taken(&path, &header),
        }
    }
}

/// Deletes the largest bones file of `dir`, of whatever ruleset, to make room for a save;
/// false when there is none.
pub fn make_room(dir: &Path) -> bool {
    let inside = |dir: &Path| std::fs::read_dir(dir).into_iter().flatten().flatten();
    let rulesets = inside(&folder(dir)).map(|e| e.path());
    let sized = rulesets
        .flat_map(|r| inside(&r))
        .filter_map(|e| Some((e.metadata().ok()?.len(), e.path())));
    let largest = sized.max();
    largest.is_some_and(|(_, path)| std::fs::remove_file(path).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datadir::write_whole;

    /// A data directory with the bones of level 3, and a second game started over it.
    fn two_games(name: &str) -> (PathBuf, PathBuf, AgentSession, AgentSession) {
        let dir = std::env::temp_dir().join(format!("nh-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut first = AgentSession::new(3).unwrap();
        let folder = folder(&dir).join(first.bones_ruleset());
        write_whole(&folder.join("D0.3"), b"head\nbody").unwrap();
        write_whole(&folder.join("note"), b"not bones").unwrap();
        let mut second = AgentSession::new(4).unwrap();
        sync(&mut first, &dir);
        sync(&mut second, &dir);
        (dir, folder, first, second)
    }

    #[test]
    fn bones_one_game_took_are_not_the_others() {
        let (dir, folder, mut first, mut second) = two_games("bones");
        assert_eq!(first.world().bones_file("D0.3"), Some("head\nbody"));
        assert_eq!(second.world().bones_files().count(), 1);
        first.world_mut().take_bones("D0.3", &mut Vec::new());
        sync(&mut first, &dir);
        assert!(!folder.join("D0.3").exists());
        sync(&mut second, &dir);
        assert_eq!(second.world().bones_file("D0.3"), None);
        assert!(make_room(&dir) && !make_room(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_did_not_change_is_not_given_again() {
        let (dir, folder, mut first, _) = two_games("unchanged");
        // the same first line: the rest is not read, so the game keeps what it was given
        std::fs::write(folder.join("D0.3"), "head\nother").unwrap();
        sync(&mut first, &dir);
        assert_eq!(first.world().bones_file("D0.3"), Some("head\nbody"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn another_games_newer_bones_are_neither_replaced_nor_deleted() {
        let (dir, folder, mut first, mut second) = two_games("newer");
        // the first takes the bones, and leaves its own there
        first.world_mut().take_bones("D0.3", &mut Vec::new());
        keep(&mut first, &dir);
        first.give_bones("D0.3", "newer\nbody");
        std::fs::write(folder.join("D0.3"), "newer\nbody").unwrap();
        // the second, not yet level with the folder, takes its old copy
        second.world_mut().take_bones("D0.3", &mut Vec::new());
        keep(&mut second, &dir);
        let kept = std::fs::read_to_string(folder.join("D0.3")).unwrap();
        assert_eq!(kept, "newer\nbody");
        // nor does a game that dies there write over them
        assert!(write_new(&folder.join("D0.3"), "third\nbody").is_err());
        sync(&mut second, &dir);
        assert_eq!(second.world().bones_file("D0.3"), Some("newer\nbody"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
