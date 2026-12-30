//! Save files: `<data dir>/save/<name>.ned`, the bytes the engine's `Save`
//! command hands back. The terminal only moves bytes; the engine reads them.

use std::io::{self, Stdout};
use std::path::{Path, PathBuf};

#[cfg(test)]
use nethacked_agent::datadir::write_whole as write_save;
pub(crate) use nethacked_agent::datadir::{safe_name, write_game};

pub(crate) use nethacked_agent::datadir::data_dir;
use nethacked_agent::{Answer, Prompt, PromptKind};

use crate::app::{ask_key, draw, read_key, App};
use crate::more::show_messages;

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
        kind: PromptKind::yes_no("yn", Some('n')),
    };
    if ask_key(stdout, app, &prompt)? != Answer::YesNo('y') {
        std::fs::remove_file(&app.save_file)?;
    }
    show_messages(stdout, app, &clock)
}

/// The save file of the hero called `name` under `dir`.
pub(crate) fn save_path(dir: &Path, name: &str) -> PathBuf {
    dir.join("save").join(format!("{}.ned", safe_name(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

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
