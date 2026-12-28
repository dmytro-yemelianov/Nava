//! What the terminal keeps in its folder for the next game: the options and the bones.

use std::path::{Path, PathBuf};

use crate::bones_files;

use nethacked_agent::{AgentSession, KeptOptions};
use nethacked_i18n::Locale;
use nethacked_sim::options::NewGameOptions;

/// The kept options and their file; without one nothing is written.
#[derive(Default)]
pub(crate) struct Keeper {
    path: Option<PathBuf>,
    kept: KeptOptions,
}

impl Keeper {
    /// The options of the file `options` in `dir`; none without the file.
    pub(crate) fn load(dir: &Path) -> Self {
        let path = dir.join("options");
        let bytes = std::fs::read(&path).unwrap_or_default();
        Self {
            kept: KeptOptions::parse(&String::from_utf8_lossy(&bytes)),
            path: Some(path),
        }
    }

    /// The options of a new game, and what is said of the lines refused.
    pub(crate) fn new_game(&self, locale: Locale) -> (NewGameOptions, Vec<String>) {
        self.kept.new_game(locale)
    }

    /// The folder the options are in, beside which the bones are.
    fn dir(&self) -> Option<&Path> {
        self.path.as_ref()?.parent()
    }

    /// Before a command: keeps the game's bones and reads what other games changed.
    pub(crate) fn sync_bones(&self, session: &mut AgentSession) {
        if let Some(dir) = self.dir() {
            bones_files::sync(session, dir);
        }
    }

    /// Gives `session` the drawn options and the bones, and keeps only what changes from
    /// now on.
    pub(crate) fn attach(&mut self, session: &mut AgentSession) {
        if let Some(dir) = self.dir() {
            bones_files::sync(session, dir);
        }
        session.set_drawn(self.kept.drawn());
        self.kept.watch(session.world());
    }

    /// Keeps the bones `session` made and deletes those it took, and writes the file if
    /// its options changed; the error's line if it cannot.
    pub(crate) fn note(&mut self, session: &mut AgentSession) -> Option<String> {
        if let Some(dir) = self.dir() {
            bones_files::keep(session, dir);
        }
        if !self.kept.note(session.world(), session.drawn()) {
            return None;
        }
        let path = self.path.as_ref()?;
        let parent = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        let written = parent.and_then(|()| std::fs::write(path, self.kept.text()));
        written.err().map(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_changed_in_one_game_is_set_in_the_next() {
        let dir = std::env::temp_dir().join(format!("nh-tui-options-{}", std::process::id()));
        let mut keeper = Keeper::load(&dir);
        let mut session = AgentSession::new(7).unwrap();
        keeper.attach(&mut session);
        assert_eq!(keeper.note(&mut session), None);
        assert!(!dir.join("options").exists(), "nothing set, nothing kept");

        assert!(session.set_option("autopickup").accepted);
        assert!(session.set_option("showexp").accepted);
        assert_eq!(keeper.note(&mut session), None);

        let mut next = Keeper::load(&dir);
        let (start, said) = next.new_game(Locale::En);
        assert!(said.is_empty(), "{said:?}");
        assert!(start.options.autopickup);
        let mut session = AgentSession::new(8).unwrap();
        next.attach(&mut session);
        assert!(session.draws("showexp") && session.draws("time"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
