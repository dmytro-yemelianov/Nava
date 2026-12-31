//! Writing the files of the data folder: whole or not at all.

use std::io;
use std::path::{Path, PathBuf};

use super::bones;

/// A hero's name as a file name: letters, digits and `-`, else `_`.
pub fn safe_name(name: &str) -> String {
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

/// Whether a write failed for want of room, which fewer bones can give.
fn no_room(e: &io::Error) -> bool {
    use io::ErrorKind::{QuotaExceeded, StorageFull};
    matches!(e.kind(), StorageFull | QuotaExceeded)
}

/// [`write_whole`] of a game, with room made for it: on a full disk bones are deleted, one at
/// a time, until it fits or none is left. No game is lost to them.
pub fn write_game(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().and_then(Path::parent);
    loop {
        match write_whole(path, bytes) {
            Err(e) if no_room(&e) && dir.is_some_and(bones::make_room) => {}
            written => return written,
        }
    }
}

/// Write `bytes` to `path`, creating its directory. The bytes go to a file
/// beside it first, so a write that fails halfway leaves an older save whole.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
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

    /// A save refused for another reason than a full disk costs no bones.
    #[test]
    fn only_a_full_disk_costs_bones() {
        let dir = std::env::temp_dir().join(format!("nh-room-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bones = bones::folder(&dir).join("D0.3");
        write_whole(&bones, b"head").unwrap();
        // a file lies where the folder of the saves should be
        std::fs::write(dir.join("save"), b"").unwrap();
        assert!(write_game(&dir.join("save").join("Ann.ned"), b"game").is_err());
        assert!(bones.exists());
        assert!(no_room(&io::Error::from(io::ErrorKind::StorageFull)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
