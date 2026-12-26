//! Where a step's windows stand among its lines, so that a frontend opens each
//! after the line C says before it (GR35-6).

use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_types::Locale;

/// C `zap.c` of a wand of enlightenment: the line, the window, the line.
#[test]
fn the_window_stands_between_the_lines_said_before_and_after_it() {
    for locale in [Locale::En, Locale::Uk] {
        let mut s = AgentSession::new(47).unwrap();
        s.set_dev(true);
        s.set_locale(locale).unwrap();
        s.stage(r#"{"items":[{"name":"wand of enlightenment"}]}"#)
            .unwrap();
        let wand = s.inventory().last().unwrap().letter;
        let reply = s.command(Command::Zap, &[Answer::Item(wand)]);
        let Reply::Done {
            messages,
            observation,
            ..
        } = reply
        else {
            panic!("{reply:?}");
        };
        assert_eq!(observation.pages.len(), 1, "{messages:?}");
        let [at] = observation.page_after[..] else {
            panic!("{:?}", observation.page_after);
        };
        let (before, after) = messages.split_at(at);
        let (known, subsides) = match locale {
            Locale::En => ("self-knowledgeable", "The feeling subsides."),
            Locale::Uk => ("себе", "Це відчуття минає."),
        };
        assert!(before.last().unwrap().contains(known), "{messages:?}");
        assert!(after.first().unwrap() == subsides, "{messages:?}");
    }
}
