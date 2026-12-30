//! The rule packs a game can be played under: those named on the server's command line and
//! the installed ones. A client names a pack by its id, never by a path.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nethacked_agent::save::ruleset_of_save;
use nethacked_data::ruleset::{Ruleset, RulesetRef};

/// Rules and what a save calls them.
pub(crate) type Rules = (Arc<Ruleset>, RulesetRef);

#[derive(Default)]
pub struct Packs {
    given: Vec<Rules>,
    installed: Option<PathBuf>,
}

fn vanilla() -> Rules {
    (Ruleset::vanilla(), RulesetRef::vanilla())
}

fn load(path: &Path) -> Result<Rules, String> {
    nethacked_pack::load_path(path)
        .map_err(|e| format!("the pack {} does not load: {e}", path.display()))
}

impl Packs {
    /// The packs installed under `installed`, and those at the paths `given`.
    pub fn new(installed: Option<PathBuf>, given: &[PathBuf]) -> Result<Self, String> {
        let given = given
            .iter()
            .map(|path| load(path))
            .collect::<Result<_, _>>()?;
        Ok(Self { given, installed })
    }

    /// The rules of the pack `id`; vanilla's for none.
    pub(crate) fn named(&self, id: Option<&str>) -> Result<Rules, String> {
        let Some(id) = id else {
            return Ok(vanilla());
        };
        if let Some(rules) = self.given.iter().find(|(_, r)| r.id == id) {
            return Ok(rules.clone());
        }
        let found = self
            .installed
            .as_deref()
            .and_then(|dir| nethacked_pack::resolve_installed(dir, id));
        match found {
            Some(pack) => load(&pack.path),
            None => Err(format!("No installed pack has the id `{id}`.")),
        }
    }

    /// The rules the save `bytes` was made under.
    pub(crate) fn of_save(&self, bytes: &[u8]) -> Result<Rules, String> {
        // a save that names none is refused by the restore, in the game's words
        match ruleset_of_save(bytes) {
            Some(wanted) => self.of_ref(&wanted),
            None => Ok(vanilla()),
        }
    }

    /// The rules a save or a recording names.
    pub(crate) fn of_ref(&self, wanted: &RulesetRef) -> Result<Rules, String> {
        let same = |id: &str, hash: &str| id == wanted.id && hash == wanted.hash;
        let base = vanilla();
        if same(&base.1.id, &base.1.hash) {
            return Ok(base);
        }
        if let Some(rules) = self.given.iter().find(|(_, r)| same(&r.id, &r.hash)) {
            return Ok(rules.clone());
        }
        let installed = self.installed.as_deref();
        let list = installed.and_then(|dir| nethacked_pack::list_installed(dir).ok());
        let found = list.into_iter().flatten().find(|p| same(&p.id, &p.hash));
        match found {
            Some(pack) => load(&pack.path),
            None => Err(format!(
                "This game needs the rule pack {} {} ({}), which is not installed.",
                wanted.id, wanted.version, wanted.hash
            )),
        }
    }
}
