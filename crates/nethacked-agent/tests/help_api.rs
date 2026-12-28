//! The texts of the help, the list of its commands and the lines of `^P` alone, as every
//! frontend gets them.

use nethacked_agent::{AgentSession, Answer, Command, MenuMode, PromptKind};
use nethacked_agent::{GameObservation, Reply};
use nethacked_data::texts;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::words;
use nethacked_sim::question::QuestionView;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Buc, Locale};

fn session(locale: Locale) -> AgentSession {
    let mut world = SimulationWorld::new_with_seed(7);
    world.set_locale(locale);
    AgentSession::new_with_world(world).unwrap()
}

fn done(reply: Reply) -> GameObservation {
    match reply {
        Reply::Done { observation, .. } => observation,
        other => panic!("{other:?}"),
    }
}

/// The page that the `row` of the menu of help shows.
fn help_page(s: &mut AgentSession, row: usize) -> Vec<String> {
    s.command(Command::Help, &[]);
    let Reply::Ask(menu) = s.command(Command::Answer, &[]) else {
        panic!("no menu of help");
    };
    let PromptKind::Menu { mode, .. } = menu.kind else {
        panic!("{menu:?}");
    };
    assert_eq!(mode, MenuMode::One);
    let picked = Answer::Menu(vec![row]);
    done(s.command(Command::Answer, &[picked])).pages.remove(0)
}

fn row_of(s: &mut AgentSession, text: &str) -> usize {
    s.command(Command::Help, &[]);
    let view: QuestionView = s.pending_question().expect("the menu of help");
    s.command(Command::Answer, &[Answer::Cancel]);
    let row = view.rows.iter().position(|r| r.text.contains(text));
    row.expect(text)
}

// C: pager.c dohelp, display_file
#[test]
fn the_help_shows_this_games_text_in_her_language_and_cs_licence() {
    let mut s = session(Locale::En);
    let (help, license) = (
        row_of(&mut s, "Long description"),
        row_of(&mut s, "license"),
    );
    let ours = |locale| words::help_text("help", locale).unwrap();
    let lines = |text: &str| text.lines().map(str::to_string).collect::<Vec<_>>();
    assert_eq!(help_page(&mut s, help), lines(ours(Locale::En)));
    assert_eq!(
        help_page(&mut s, license),
        texts::help_text("license").unwrap()
    );
    let mut s = session(Locale::Uk);
    assert_eq!(help_page(&mut s, help), lines(ours(Locale::Uk)));
}

// C: files.c read_tribute (putmsghistory)
#[test]
fn the_attribution_of_a_novel_is_told_by_the_list_of_old_lines_alone() {
    let mut s = session(Locale::En);
    let w = s.world_mut();
    let at = nethacked_arena::ItemLocation::Floor(w.hero_coord());
    let novel = w
        .ruleset
        .create_item_record_by_id(K::SPE_NOVEL, at, Buc::Uncursed);
    let novel = w.arena.spawn_item(novel.unwrap());
    let novel = w.addinv_nomerge(novel, &mut Vec::new());
    let index = w.invent().iter().position(|i| *i == novel).unwrap();
    s.step(ActionAst::Read(index)).unwrap();
    let old = |l: &String| l.contains("by Terry Pratchett; passage #");
    assert_eq!(s.messages().iter().filter(|l| old(l)).count(), 1);
    let shown = s.get_observation();
    assert!(!shown.pages.is_empty() && !shown.pages[0].iter().any(old));
}

// C: pager.c domenucontrols; options.c show_menu_controls
#[test]
fn the_help_lists_the_keys_of_a_menu() {
    let mut s = session(Locale::En);
    let row = row_of(&mut s, "menu control keys");
    let page = help_page(&mut s, row);
    assert_eq!(page[0], "Menu control keys:");
    assert_eq!(page[4], "  Select     .      ,");
    assert_eq!(page[8], "   Go to     >      Next page");
    assert_eq!(
        page[15],
        "   Other   Return   Accept current choice(s) and dismiss menu"
    );
    assert_eq!(page[16], "           Enter    Same as Return");
}
