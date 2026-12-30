//! The end of a game: drive `Command::Disclose` to `Ended`, then keep the
//! high-score list (`<data dir>/record`) and the dumplog
//! (`<data dir>/dumplog/<name>-<turn>.txt`). The engine decides every question,
//! page and score line; the terminal asks, shows and moves files.

use crate::app::{ask_answer, draw, App};
use crate::saves::data_dir;
use nethacked_agent::datadir::keep_end;
use nethacked_agent::datadir::record_path;
pub(crate) use nethacked_agent::datadir::set_end_context as set_context;
use nethacked_agent::{
    score_list, scores_asked, Answer, Command, EndSummary, Prompt, PromptKind, Reply,
};
use nethacked_i18n::Locale;
use std::io::{self, Stdout};
use std::path::Path;

/// The lines of the score list the start screen opens.
pub(crate) fn score_lines(dir: &Path, locale: Locale) -> Vec<String> {
    let text = std::fs::read(record_path(dir)).unwrap_or_default();
    score_list(&String::from_utf8_lossy(&text), locale)
}

/// The lines of `-s` for the record in `dir`.
pub(crate) fn asked_scores(dir: &Path, args: &[String], name: &str, locale: Locale) -> Vec<String> {
    let text = std::fs::read(record_path(dir)).unwrap_or_default();
    scores_asked(&String::from_utf8_lossy(&text), args, name, locale)
}

/// Keep what the end produced; a failed write is said on the top line.
fn keep_results(app: &mut App, dir: &Path, summary: &EndSummary) {
    let view = app.session.view();
    let (name, turn) = (view.hero_name().to_owned(), view.turn());
    let results = keep_end(dir, &name, turn, summary);
    // the bones of the end's second half
    let _ = app.keeper.note(&mut app.session);
    if let Err(e) = results {
        app.message = format!("{}: {e}", dir.display());
    }
}

/// C `end.c done`'s tail: the questions and pages, the tombstone, the score
/// list, then `Ended`. Leaves the session done.
pub(crate) fn run_end_flow(stdout: &mut Stdout, app: &mut App) -> io::Result<()> {
    // C `tty_yn_function` calls `more()` first: the last death page ("You
    // die...") is read before the first question.
    let last = std::mem::take(&mut app.message);
    if !last.is_empty() {
        draw(stdout, app, &format!("{last} {}", app.session.more_label()))?;
        crate::app::read_key(stdout)?;
    }
    let dir = data_dir();
    end_questions(app, &dir, |app, prompt| ask_answer(stdout, app, prompt))?;
    let note = std::mem::take(&mut app.message);
    if !note.is_empty() {
        draw(stdout, app, &note)?;
        crate::app::read_key(stdout)?;
    }
    Ok(())
}

/// The questions and pages of the end, each answered by `ask`, up to `Ended`,
/// whose results are kept in `dir`. Leaves the session done.
pub(crate) fn end_questions(
    app: &mut App,
    dir: &Path,
    mut ask: impl FnMut(&mut App, &Prompt) -> io::Result<Answer>,
) -> io::Result<()> {
    set_context(&mut app.session, dir);
    let mut answers = Vec::new();
    loop {
        match app.session.command(Command::Disclose, &answers) {
            Reply::Ask(prompt) => answers.push(ask(app, &prompt)?),
            Reply::Ended(summary) => {
                keep_results(app, dir, &summary);
                break;
            }
            Reply::Refused { message } => {
                app.message = message;
                break;
            }
            Reply::Done { .. } | Reply::Saved { .. } => break,
        }
    }
    // The results are kept: a hangup from here on has nothing left to do.
    app.done = true;
    Ok(())
}

/// What C reads at a question once the terminal is gone.
pub(crate) fn refusal(kind: &PromptKind) -> Answer {
    match kind {
        PromptKind::YesNo { .. } => Answer::YesNo('n'),
        _ => Answer::Cancel,
    }
}

/// C `done()` after a hangup (`done_hup`): nothing is drawn or asked. The
/// disclosure questions are skipped (`done_stopprint`), the record line and
/// the dumplog are kept. Leaves the session done.
pub(crate) fn end_without_input(app: &mut App, dir: &Path) {
    set_context(&mut app.session, dir);
    let mut answers = Vec::new();
    loop {
        match app.session.command(Command::Disclose, &answers) {
            Reply::Ask(prompt) => answers.push(refusal(&prompt.kind)),
            Reply::Ended(summary) => {
                keep_results(app, dir, &summary);
                break;
            }
            _ => break,
        }
    }
    app.done = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_agent::datadir::{append_xlog, read_record, update_record};
    use nethacked_agent::AgentSession;

    fn quit_app(dir: &Path) -> App {
        use nethacked_agent::Answer;
        let mut session = AgentSession::new(3).unwrap();
        set_context(&mut session, dir);
        session.command(Command::Quit, &[]);
        session.command(Command::Quit, &[Answer::YesNo('y')]);
        App {
            session,
            seed: 3,
            message: String::new(),
            save_file: dir.join("save/hero.ned"),
            done: false,
            farewell: None,
            keeper: Default::default(),
            clip: Default::default(),
        }
    }

    // GR39-19: two games that end at once both stay in the record
    #[test]
    fn two_ends_at_once_lose_no_line() {
        let dir = std::env::temp_dir().join(format!("nh-tui-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // a record holds few lines of one hero, so each end is another's
        let add = |who: char| {
            for i in 0..40 {
                let numbers = "3.7.0 100 0 1 1 0 10 1 20261228 20261228";
                let uid = u32::from(who) * 100 + i;
                let line = format!("{numbers} {uid} Val Hum Fem Law {who}{i},quit");
                update_record(&dir, &line).unwrap();
            }
        };
        std::thread::scope(|s| {
            s.spawn(|| add('a'));
            s.spawn(|| add('b'));
        });
        assert_eq!(read_record(&dir).len(), 80);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dead_hero_is_not_saved_after_a_hangup_but_the_end_is_kept() {
        let dir = std::env::temp_dir().join(format!("nh-tui-hupend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = quit_app(&dir);
        assert!(app.session.world().game_end().is_some());
        crate::app::end_after_hangup(&mut app, &dir).unwrap();
        assert!(app.done);
        assert!(record_path(&dir).exists(), "the record line is kept");
        assert!(!app.save_file.exists(), "a dead hero is not saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// C `dosacrifice` on the Astral high altar, then the end without a
    /// terminal: her words and her line in the record.
    #[test]
    fn an_ascension_ends_with_her_words_and_her_line() {
        use nethacked_agent::Answer;
        for (locale, words) in [
            (Locale::En, "went to your reward with"),
            (Locale::Uk, "отримали свою нагороду з"),
        ] {
            let dir = std::env::temp_dir()
                .join(format!("nh-tui-ascend-{}-{locale:?}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let mut app = quit_app(&dir);
            let mut s = AgentSession::new(19).unwrap();
            s.set_dev(true);
            s.set_locale(locale).unwrap();
            // a game of no points is not recorded (C topten): she has gold
            let stage = r#"{"goto":"astral","items":[{"name":"gold piece","qty":500},
                {"name":"Amulet of Yendor"}]}"#;
            s.stage(stage).unwrap();
            s.stage(r#"{"terrain":[{"kind":"high_altar"}]}"#).unwrap();
            let amulet = s.inventory().last().unwrap().letter;
            let offered = s.command(Command::Offer, &[Answer::Item(amulet)]);
            assert!(matches!(offered, Reply::Done { observation, .. } if observation.is_game_over));
            app.session = s;
            crate::app::end_after_hangup(&mut app, &dir).unwrap();
            assert!(app.done && !app.save_file.exists());
            let record = std::fs::read_to_string(record_path(&dir)).unwrap();
            assert!(record.contains(",ascended"), "{record}");
            let log = std::fs::read_dir(dir.join("dumplog")).unwrap().next();
            let log = std::fs::read_to_string(log.unwrap().unwrap().path()).unwrap();
            assert!(log.contains(words), "{log}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn quit_ends_through_disclose_and_writes_a_fresh_record() {
        use nethacked_agent::{Answer, PromptKind};
        let dir = std::env::temp_dir().join(format!("nh-tui-end-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut session = AgentSession::new(3).unwrap();
        set_context(&mut session, &dir);
        let Reply::Ask(_) = session.command(Command::Quit, &[]) else {
            panic!("quit asks");
        };
        let Reply::Done { observation, .. } = session.command(Command::Quit, &[Answer::YesNo('y')])
        else {
            panic!("quit ends");
        };
        assert!(observation.is_game_over);
        let mut answers = Vec::new();
        let summary = loop {
            match session.command(Command::Disclose, &answers) {
                Reply::Ask(p) => answers.push(match p.kind {
                    PromptKind::YesNo { .. } => Answer::YesNo('n'),
                    _ => Answer::Cancel,
                }),
                Reply::Ended(s) => break s,
                other => panic!("unexpected {other:?}"),
            }
        };
        update_record(&dir, &summary.record_line).unwrap();
        assert!(record_path(&dir).exists());
        // C: topten.c writexlentry: appended, a line a game
        append_xlog(&dir, &summary.xlog_line).unwrap();
        append_xlog(&dir, &summary.xlog_line).unwrap();
        let xlog = std::fs::read_to_string(dir.join("xlogfile")).unwrap();
        assert_eq!(xlog, summary.xlog_line.repeat(2));
        assert!(xlog.starts_with("version="), "{xlog}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_lines_fit_a_narrow_terminal() {
        let session = AgentSession::new(3).unwrap();
        for width in [0, 1, 20, 40, 59, 80] {
            for line in session.status_lines(width, true, true) {
                assert!(line.chars().count() <= width.max(1), "{width}: {line}");
            }
        }
    }
}
