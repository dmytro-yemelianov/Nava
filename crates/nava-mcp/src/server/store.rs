//! The games directory: a file a game, one server at a time.
//!
//! A game's file is one line of JSON about it ([`Meta`]) and then the engine's save. It is
//! written whole or not at all.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use nava_agent::datadir::{data_dir, write_game};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{BranchOf, Held};

const EXTENSION: &str = "game";
/// The extension of a game's recording, beside its file.
const RECORDING: &str = "record";
/// The bytes of an id, two hex digits each.
const ID_BYTES: usize = 16;

/// What a game's file says before the save: the line of `list_games` and what the save
/// does not hold.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Meta {
    pub name: String,
    pub role: String,
    pub turn: u64,
    pub place: String,
    pub pack: Option<String>,
    pub over: bool,
    /// The options a frontend draws by, which the save has none of.
    pub drawn: Vec<(String, bool)>,
    /// The open question.
    pub held: Option<Held>,
    /// The reply that ended the game.
    pub last: Option<Value>,
    /// The lines of the recording that this save covers.
    pub lines: usize,
    /// The game this one is a branch of: its score is not recorded.
    pub branch: Option<BranchOf>,
}

/// A directory of games, locked against a second server while this one lives.
pub(crate) struct Store {
    dir: PathBuf,
    #[cfg_attr(not(unix), allow(dead_code))]
    lock: File,
}

/// Unlocked by name: a process forked meanwhile holds the descriptor until it has
/// started its program.
#[cfg(unix)]
impl Drop for Store {
    fn drop(&mut self) {
        use std::os::fd::AsRawFd;
        // SAFETY: the descriptor is that of the lock file, which is open
        unsafe { libc::flock(self.lock.as_raw_fd(), libc::LOCK_UN) };
    }
}

/// The directory of the server's games: `NAVA_GAMES`, else `mcp` of the data folder.
pub fn games_dir() -> PathBuf {
    let named = std::env::var_os("NAVA_GAMES").filter(|v| !v.is_empty());
    named.map_or_else(|| data_dir().join("mcp"), PathBuf::from)
}

/// The recordings of the directory `dir`, the one written last first.
pub fn recordings(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join("games")) else {
        return Vec::new();
    };
    let found = entries.flatten().filter_map(|entry| {
        let path = entry.path();
        let written = entry.metadata().ok()?.modified().ok()?;
        (path.extension()? == RECORDING).then_some((written, path))
    });
    let mut found: Vec<_> = found.collect();
    found.sort_by(|a, b| b.cmp(a));
    found.into_iter().map(|(_, path)| path).collect()
}

/// The recording of the directory `dir` that was written last.
pub fn newest_recording(dir: &Path) -> Option<PathBuf> {
    recordings(dir).into_iter().next()
}

/// Whether `id` has the form of a game's id. Only such a text becomes a path.
pub(crate) fn is_id(id: &str) -> bool {
    id.len() == 2 * ID_BYTES && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A new id, from the system's random source.
pub(crate) fn new_id() -> String {
    let mut bytes = [0u8; ID_BYTES];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(unix)]
fn lock(path: &Path) -> io::Result<File> {
    use std::os::fd::AsRawFd;
    let file = File::create(path)?;
    // SAFETY: the descriptor is that of `file`, which is open
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}

/// Windows: no other may open the file while it is open.
#[cfg(windows)]
fn lock(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut how = std::fs::OpenOptions::new();
    how.create(true).write(true).share_mode(0).open(path)
}

impl Store {
    pub(crate) fn open(dir: PathBuf) -> Result<Self, String> {
        let shown = dir.display().to_string();
        std::fs::create_dir_all(dir.join("games"))
            .map_err(|e| format!("cannot make the games directory {shown}: {e}"))?;
        let lock = lock(&dir.join("lock")).map_err(|e| {
            format!("cannot lock the games directory {shown} (is another server using it? Share one with --http, or set NAVA_GAMES): {e}")
        })?;
        Ok(Self { dir, lock })
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// The file of the game `id`, which must have [`is_id`]'s form.
    fn path(&self, id: &str) -> PathBuf {
        debug_assert!(is_id(id));
        self.dir.join("games").join(format!("{id}.{EXTENSION}"))
    }

    /// The recording of the game `id`, which must have [`is_id`]'s form.
    pub(crate) fn recording(&self, id: &str) -> PathBuf {
        self.path(id).with_extension(RECORDING)
    }

    /// Removes the recording of a game that was never begun.
    pub(crate) fn drop_recording(&self, id: &str) {
        let _ = std::fs::remove_file(self.recording(id));
    }

    pub(crate) fn write(&self, id: &str, meta: &Meta, save: &[u8]) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(meta)?;
        bytes.push(b'\n');
        bytes.extend_from_slice(save);
        write_game(&self.path(id), &bytes)
    }

    /// The game's file: what is said of it and the save.
    pub(crate) fn read(&self, id: &str) -> Result<(Meta, Vec<u8>), String> {
        let bytes = std::fs::read(self.path(id)).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => format!("No game {id}. list_games gives the ids."),
            _ => format!("The save of game {id} cannot be read: {e}"),
        })?;
        let end = bytes.iter().position(|&b| b == b'\n');
        let meta = end.and_then(|at| serde_json::from_slice(&bytes[..at]).ok());
        match (meta, end) {
            (Some(meta), Some(at)) => Ok((meta, bytes[at + 1..].to_vec())),
            _ => Err(format!(
                "The save of game {id} is broken and cannot be opened."
            )),
        }
    }

    /// Every game of the directory, by id, with what its file says of it; `None` for a
    /// broken one.
    pub(crate) fn list(&self) -> Vec<(String, Option<Meta>)> {
        let entries = std::fs::read_dir(self.dir.join("games"));
        let ids = entries.into_iter().flatten().flatten().filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let id = name.strip_suffix(EXTENSION)?.strip_suffix('.')?;
            is_id(id).then(|| id.to_string())
        });
        let mut games: Vec<_> = ids.map(|id| (id.clone(), self.first_line(&id))).collect();
        games.sort_by(|a, b| a.0.cmp(&b.0));
        games
    }

    fn first_line(&self, id: &str) -> Option<Meta> {
        let mut line = String::new();
        let file = File::open(self.path(id)).ok()?;
        BufReader::new(file).read_line(&mut line).ok()?;
        serde_json::from_str(&line).ok()
    }
}
