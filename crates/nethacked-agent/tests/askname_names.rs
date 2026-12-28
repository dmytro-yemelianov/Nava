//! The name a page's hero is given (C `tty_askname`, `plnamesuffix`) and what carries it: the
//! save, the score list, the dumplog.

use nethacked_agent::{
    score_list, AgentSession, Answer, Chooser, ChooserStep, Command, PromptKind, Reply,
};
use nethacked_data::choice::CharacterPicks;
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::PetType;
use nethacked_sim::askname::{askname_line, askname_takes, PL_NSIZ};
use nethacked_types::Locale;

#[test]
fn askname_keeps_letters_of_any_alphabet() {
    assert_eq!(askname_line("Оксана Ґудзь,Jr.'7"), "Оксана_Ґудзь_Jr__7");
    // a digit not at the start; the suffixes' dash and `@` stay
    assert_eq!(askname_line("7of9-Rog@x"), "_of9-Rog@x");
    assert_eq!(askname_line(&"ї".repeat(40)).chars().count(), PL_NSIZ - 1);
    assert_eq!(askname_line(""), "");
}

#[test]
fn askname_asks_again_while_no_name_is_left() {
    assert!(askname_takes("Боб-Rog"));
    assert!(!askname_takes(""));
    assert!(!askname_takes("-Rog-orc"));
}

fn hero(name: &str) -> AgentSession {
    let picks = CharacterPicks::default();
    let mut chooser = Chooser::new(7, name, PetType::None, picks, Locale::Uk);
    while chooser.step() == ChooserStep::Asking {
        chooser.key('a');
    }
    chooser
        .into_session(Ruleset::vanilla(), RulesetRef::vanilla())
        .expect("a character")
        .expect("a game")
}

#[test]
fn a_cyrillic_name_goes_through_the_save_and_the_end() {
    let name = askname_line("Мар'яна Ґудзь-Val");
    assert_eq!(name, "Мар_яна_Ґудзь-Val");
    let session = hero(&name);
    let (mut restored, greeting) = AgentSession::restore(&session.save_bytes()).expect("restored");
    assert!(greeting.iter().any(|l| l.contains("Мар_яна_Ґудзь")));
    let status = restored.status_lines(80, false, false);
    assert!(status.iter().any(|l| l.contains("Мар_яна_Ґудзь")));

    // quit and be told everything: the score list cuts the name (C `NAMSZ`), the dumplog not
    let quit = restored.command(Command::Quit, &[Answer::YesNo('y')]);
    assert!(matches!(quit, Reply::Done { .. }));
    let mut answers = Vec::new();
    let summary = loop {
        assert!(answers.len() < 30, "the disclosure never ended");
        match restored.command(Command::Disclose, &answers) {
            Reply::Ask(p) => answers.push(match p.kind {
                PromptKind::Page { .. } => Answer::Cancel,
                _ => Answer::YesNo('n'),
            }),
            Reply::Ended(summary) => break summary,
            other => panic!("unexpected reply {other:?}"),
        }
    };
    assert!(
        summary.record_line.contains(" Мар_яна_Ґу,"),
        "{}",
        summary.record_line
    );
    assert!(
        summary.dumplog.contains("Мар_яна_Ґудзь"),
        "{}",
        summary.dumplog
    );
    // a game of no points ends C's list: give this one some
    let record = summary.record_line.replacen("5.0.1 0 ", "5.0.1 100 ", 1);
    let listed = score_list(&record, Locale::Uk);
    assert!(
        listed.iter().any(|l| l.contains("Мар_яна_Ґу")),
        "{listed:?}"
    );
}
