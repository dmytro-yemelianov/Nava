//! The packs a player has: the folders of those she edits, in `src` of the packs folder, and
//! beside it the built packs, which games are played with.

use super::ready::ready;
use super::source::{write_whole, Place, Source};
use nava_data::ruleset::RulesetRef;
use nava_pack::{
    build_from_files, default_packs_dir, list_installed, nhpack_to_bytes, read_pack_files_from_dir,
    InstalledPack, PackFiles,
};
use std::path::{Path, PathBuf};
use toml::Value;

pub(crate) struct Shelf {
    packs: PathBuf,
}

/// The name of a folder for a pack called `name`: Latin letters, digits and dashes.
fn slug(name: &str) -> String {
    let latin = |c: char| match c {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "h",
        'ґ' => "g",
        'д' => "d",
        'е' => "e",
        'є' => "ie",
        'ж' => "zh",
        'з' => "z",
        'и' => "y",
        'і' => "i",
        'ї' => "i",
        'й' => "i",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'у' => "u",
        'ф' => "f",
        'х' => "kh",
        'ц' => "ts",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "shch",
        'ю' => "iu",
        'я' => "ia",
        'ь' | '\'' | '’' => "",
        _ => "-",
    };
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        match c.is_ascii_alphanumeric() {
            true => out.push(c),
            false => out.push_str(latin(c)),
        }
    }
    let words: Vec<&str> = out.split('-').filter(|w| !w.is_empty()).collect();
    let id: String = words.join("-").chars().take(40).collect();
    match id.trim_matches('-') {
        "" => "my-pack".into(),
        id => id.into(),
    }
}

/// `0.1.0` -> `0.1.1`: the last number of the version.
fn next(version: &str) -> String {
    let at = version.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    match version[at..].parse::<u32>() {
        Ok(n) if n < u32::MAX => format!("{}{}", &version[..at], n + 1),
        _ => format!("{version}.1"),
    }
}

fn hash(path: &Path) -> Option<String> {
    nava_pack::load_nhpack(path).ok().map(|(_, of)| of.hash)
}

impl Shelf {
    /// The player's own; `None` where the system names no folder for it.
    pub fn open() -> Option<Shelf> {
        default_packs_dir().map(Shelf::at)
    }

    pub fn at(packs: PathBuf) -> Shelf {
        Shelf { packs }
    }

    fn sources(&self) -> PathBuf {
        self.packs.join("src")
    }

    /// The folders of the packs she edits.
    pub fn own(&self) -> Vec<PathBuf> {
        let there = std::fs::read_dir(self.sources());
        let there = there.into_iter().flatten().flatten().map(|e| e.path());
        let mut dirs: Vec<_> = there.filter(|d| d.join("pack.toml").is_file()).collect();
        dirs.sort();
        dirs
    }

    /// What the pack in `dir` is called; its folder's name when it does not say.
    pub fn name(dir: &Path) -> String {
        let text = std::fs::read_to_string(dir.join("pack.toml")).unwrap_or_default();
        let read: toml::Table = text.parse().unwrap_or_default();
        let name = read.get("name").and_then(Value::as_str);
        let folder = || dir.file_name().unwrap_or_default().to_string_lossy();
        name.map_or_else(|| folder().into_owned(), String::from)
    }

    pub(super) fn read(&self, dir: PathBuf) -> Result<Source, String> {
        let files = read_pack_files_from_dir(&dir).map_err(|e| e.to_string())?;
        Ok(Source::new(Some(dir), files))
    }

    /// The built packs whose sources are not here, the last version of each.
    pub fn installed(&self) -> Vec<InstalledPack> {
        let own = self.own();
        let has_source = |id: &str| {
            let own = own.iter().any(|d| d.file_name().is_some_and(|n| n == id));
            own || ready().any(|(known, _)| known == id)
        };
        let all = list_installed(&self.packs).unwrap_or_default();
        let mut last: Vec<InstalledPack> = Vec::new();
        for pack in all.into_iter().filter(|p| !has_source(&p.id)) {
            last.retain(|p| p.id != pack.id);
            last.push(pack);
        }
        last
    }

    /// A new pack `name` with the `files` of another, or with nothing changed yet.
    pub(super) fn create(&self, name: &str, files: Option<&PackFiles>) -> Result<Source, String> {
        let id = slug(name);
        let taken = |id: &str| {
            let built = list_installed(&self.packs).unwrap_or_default();
            self.sources().join(id).exists()
                || ready().any(|(known, _)| known == id)
                || built.iter().any(|p| p.id == id)
        };
        let ids = (2..).map(|n| format!("{id}-{n}"));
        let id = std::iter::once(id.clone()).chain(ids).find(|id| !taken(id));
        let id = id.expect("a free name");
        let dir = self.sources().join(&id);
        let empty = || PackFiles([("pack.toml".to_string(), String::new())].into());
        let mut source = Source::new(None, files.cloned().unwrap_or_else(empty));
        let manifest = [
            ("id", id.as_str()),
            ("name", name),
            ("version", "0.1.0"),
            ("base", "vanilla"),
        ];
        for (key, value) in manifest {
            source.set(&Place::Manifest(key), Some(Value::String(value.into())))?;
        }
        let write =
            |(file, text): (&String, &String)| write_whole(&dir.join(file), text.as_bytes());
        let written: std::io::Result<()> = source.files.0.iter().try_for_each(write);
        written.map_err(|e| format!("{}: {e}", dir.display()))?;
        self.read(dir)
    }

    /// Deletes the files of the pack in `dir`, and the folder when nothing else is in it. The
    /// packs built from it stay: her saved games need them.
    pub fn delete(&self, dir: &Path) -> std::io::Result<()> {
        let files = read_pack_files_from_dir(dir).map_err(std::io::Error::other)?;
        for file in files.0.keys() {
            std::fs::remove_file(dir.join(file))?;
        }
        // a folder with something of hers in it stays
        let _ = std::fs::remove_dir(dir.join("i18n"));
        let _ = std::fs::remove_dir(dir);
        Ok(())
    }

    /// The built pack of `source`, for a game. A built pack of the same version that differs
    /// is not written over, as a saved game may need it: the version goes up.
    pub(super) fn build(&self, source: &mut Source) -> Result<PathBuf, String> {
        source.reload()?;
        loop {
            let (pack, _) = build_from_files(&source.files).map_err(|e| e.to_string())?;
            let (id, version) = (&pack.manifest.id, &pack.manifest.version);
            let name = format!("{id}-{version}.nhpack");
            if name.contains(['/', '\\']) {
                return Err(format!("{name}?"));
            }
            let path = self.packs.join(name);
            // the hash is that of the rules: the names in a language are not in it
            if !path.exists() || hash(&path).as_ref() == Some(&pack.hash) {
                let bytes = nhpack_to_bytes(&pack);
                if std::fs::read(&path).ok().as_ref() == Some(&bytes) {
                    return Ok(path);
                }
                let written = write_whole(&path, &bytes);
                return match written {
                    Ok(()) => Ok(path),
                    Err(e) => Err(format!("{}: {e}", path.display())),
                };
            }
            let next = Value::String(next(version));
            source.set(&Place::Manifest("version"), Some(next))?;
        }
    }

    /// The built pack with the rules `of`, which a saved game names.
    pub fn find(&self, of: &RulesetRef) -> Option<PathBuf> {
        let mut all = list_installed(&self.packs).ok()?.into_iter();
        all.find(|p| (&p.id, &p.version, &p.hash) == (&of.id, &of.version, &of.hash))
            .map(|p| p.path)
    }
}
