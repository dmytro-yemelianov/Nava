//! The pages of the engine in the terminal, by its keys, in both languages:
//! what `run_command` hands to the full-screen window.

use crate::flow_tests::{play, play_question, session, Played};
use nethacked_types::Locale;

const LOCALES: [Locale; 2] = [Locale::En, Locale::Uk];

fn window(played: &Played) -> &str {
    let [page] = played.pages.as_slice() else {
        panic!("one window: {played:#?}");
    };
    page
}

#[test]
fn the_lists_of_the_hero_open_a_window_each() {
    for loc in LOCALES {
        let uk = loc == Locale::Uk;
        for (name, en_word, uk_word) in [
            ("attributes", "Basics:", "Основне"),
            ("conduct", "Voluntary challenges", "Добровільні"),
            ("chronicle", "Logged events", "Записані події"),
        ] {
            let played = play(&mut session(loc, "{}"), "#", &[name]);
            let word = if uk { uk_word } else { en_word };
            assert!(window(&played).contains(word), "{name}: {played:#?}");
        }
    }
}

#[test]
fn an_empty_list_is_one_line_and_no_window() {
    for loc in LOCALES {
        for name in ["vanquished", "genocided"] {
            let played = play(&mut session(loc, "{}"), "#", &[name]);
            assert!(played.pages.is_empty(), "{played:#?}");
            assert!(!played.messages.is_empty(), "{played:#?}");
        }
    }
}

#[test]
fn the_oracles_major_consultation_opens_her_window() {
    let stage = r#"{"items":[{"name":"gold piece","qty":2000}],
        "monsters":[{"name":"Oracle","dx":1,"peaceful":true}]}"#;
    for loc in LOCALES {
        // the minor one is refused; the major one has a window
        let mut s = session(loc, stage);
        play(&mut s, "#", &["chat", "l"]);
        let played = play_question(&mut s, &["n", "y"]);
        let word = match loc {
            Locale::Uk => "Пророчиця",
            Locale::En => "The Oracle",
        };
        assert!(window(&played).contains(word), "{played:#?}");
    }
}

#[test]
fn a_novel_opens_its_passage_in_a_window() {
    for loc in LOCALES {
        let mut s = session(loc, r#"{"items":[{"name":"novel"}]}"#);
        let inventory = s.inventory();
        let novel = inventory.last().expect("the novel").letter.to_string();
        let played = play(&mut s, "r", &[&novel]);
        assert!(window(&played).contains("Terry Pratchett"), "{played:#?}");
    }
}

/// C `questpgr.c com_pager`: a quest text of several lines is a window with no
/// title; the leader's first one, on `#chat`.
#[test]
fn a_quest_leaders_first_words_open_a_window() {
    for loc in LOCALES {
        let mut s = session(
            loc,
            r#"{"monsters":[{"name":"Norn","dx":1,"peaceful":true}]}"#,
        );
        let played = play(&mut s, "#", &["chat", "l"]);
        let text = window(&played);
        let (home, fate) = match loc {
            Locale::En => ("Shrine of Destiny\nat last.", "\"Let me read your fate..."),
            Locale::Uk => ("Святилища Долі. Нам", "Дай-но прочитаю твою долю..."),
        };
        assert!(text.contains(home), "{text}");
        assert!(text.contains(fate), "{text}");
    }
}
