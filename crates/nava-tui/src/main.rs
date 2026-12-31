//! Nava Terminal User Interface (TUI).
//!
//! Classic ASCII 80x21 NetHack presentation layer running directly on Crossterm.
//! The terminal holds no game rules: it sends commands to the engine's command
//! API (`AgentSession::command`) and draws what comes back.

use crate::app::{end_after_hangup, run, App};
use crate::args::{parse_args, TuiArgs};
use crate::chargen::{choose, StartScreen};
use crate::keep::Keeper;
use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use nava_agent::datadir::scores_dir;
use nava_agent::{AgentSession, Chooser};
use nava_data::ruleset::{Ruleset, RulesetRef};
use nava_sim::options::{NewGameOptions, PlayMode};
use std::io::{self, stdout, Stdout};
use std::sync::Arc;

mod app;
mod args;
mod chargen;
mod clip;
#[cfg(test)]
mod clip_tests;
#[cfg(test)]
mod comfort_tests;
mod cursor;
#[cfg(test)]
mod end_flow_tests;
mod endgame;
#[cfg(test)]
mod flow_tests;
mod frame;
mod handbook;
#[cfg(test)]
mod headless_tests;
mod input;
mod keep;
mod keys;
#[cfg(test)]
mod level_tests;
#[cfg(test)]
mod map_tests;
mod menu_style;
mod modals;
mod more;
mod packs;
mod pad;
#[cfg(test)]
mod page_tests;
mod pager;
mod prompts;
#[cfg(test)]
mod question_tests;
mod render;
#[cfg(test)]
mod repair_tests;
mod saves;
mod standing;
mod status_draw;
mod top;

struct TerminalGuard;

impl TerminalGuard {
    pub fn new(stdout: &mut Stdout) -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(e) = execute!(stdout, EnterAlternateScreen, Hide) {
            let _ = disable_raw_mode();
            return Err(e);
        }
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = stdout();
        let _ = execute!(stdout, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

use std::io::Write as _;

fn fail(msg: impl std::fmt::Display) -> ! {
    // After a hangup stderr can be the terminal that is gone: eprintln! would panic (101).
    let _ = writeln!(std::io::stderr(), "{msg}");
    std::process::exit(1);
}

/// The ruleset of `--pack`, or vanilla.
fn load_ruleset(args: &TuiArgs) -> (Arc<Ruleset>, RulesetRef) {
    load_rules(args.pack_path.as_deref()).unwrap_or_else(|e| fail(e))
}

/// The rules of the game to come: what she chose among the packs, else those of `--pack`,
/// else those her saved game was played by. `None` when she closed the packs of `--packs`.
fn rules_of_game(
    stdout: &mut Stdout,
    args: &TuiArgs,
    save_file: &std::path::Path,
) -> io::Result<Option<(Arc<Ruleset>, RulesetRef)>> {
    let saved = std::fs::read(save_file).ok();
    let saved = saved.and_then(|bytes| nava_agent::save::ruleset_of_save(&bytes));
    if args.packs {
        let mut said = None;
        loop {
            let chosen = match packs::open(stdout, args.locale, said)? {
                None => return Ok(None),
                Some(packs::Chosen::Original) => None,
                Some(packs::Chosen::Pack(path)) => Some(path),
            };
            let (rules, of) = load_rules(chosen.as_deref())?;
            if saved.as_ref().is_none_or(|saved| *saved == of) {
                return Ok(Some((rules, of)));
            }
            said = Some(nava_i18n::PackLine::SavedOther);
        }
    }
    let its_own = || packs::Shelf::open()?.find(saved.as_ref()?);
    let path = args.pack_path.clone().or_else(its_own);
    load_rules(path.as_deref()).map(Some)
}

fn load_rules(path: Option<&std::path::Path>) -> io::Result<(Arc<Ruleset>, RulesetRef)> {
    let Some(path) = path else {
        return Ok((Ruleset::vanilla(), RulesetRef::vanilla()));
    };
    let loaded = nava_pack::load_path(path);
    loaded.map_err(|e| io::Error::other(format!("error loading pack {}: {e}", path.display())))
}

/// Installed before the guard so a panic anywhere restores the terminal first.
fn install_panic_hook() {
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        prev_hook(info);
    }));
}

/// A restored session, the lines it greets with and those of its clock.
type Greeted = (AgentSession, Vec<String>, Vec<String>);

/// The saved game of `save_file`, deleted once read unless she is asked about it
/// ([`AgentSession::keep_save_question`]); `None` without one. `Err` is the
/// engine's message for a save it refused; the file stays.
fn restore_session(
    ruleset: Arc<Ruleset>,
    ruleset_ref: &RulesetRef,
    save_file: &std::path::Path,
    mode: PlayMode,
) -> io::Result<Option<Result<Greeted, String>>> {
    let Ok(bytes) = std::fs::read(save_file) else {
        return Ok(None);
    };
    let restored = AgentSession::restore_with_ruleset(&bytes, ruleset, ruleset_ref);
    let restored = restored.map(|(mut session, greeting)| {
        session.restored_under(mode);
        let clock = session.start_host_clock();
        (session, greeting, clock)
    });
    // C: restore.c dorecover deletes the file of a normal game at once
    if let Ok((session, ..)) = &restored {
        if session.keep_save_question().is_none() {
            std::fs::remove_file(save_file)?;
        }
    }
    Ok(Some(restored))
}

// GR38-8. C: allmain.c moveloop_preamble (`iflags.deferred_X`)
#[test]
fn a_restored_game_is_asked_about_the_explore_mode() {
    let file = std::env::temp_dir().join(format!("nh-tui-mode-{}", std::process::id()));
    for (mode, asked) in [(PlayMode::Normal, false), (PlayMode::Explore, true)] {
        let new = AgentSession::new(7).unwrap();
        let bytes = at_host_time((new, Vec::new())).0.save_bytes();
        std::fs::write(&file, bytes).unwrap();
        let (rules, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
        let restored = restore_session(rules, &of, &file, mode).unwrap();
        let (session, ..) = restored.expect("a save").expect("whole");
        assert_eq!(session.pending_question().is_some(), asked);
    }
}

/// A new game of the character chosen: it, the legend and the greeting.
fn new_session(
    args: &TuiArgs,
    mut session: AgentSession,
) -> io::Result<(AgentSession, Vec<String>, Vec<String>)> {
    let _ = session.set_locale(args.locale);
    session.set_dev(args.dev);
    if let Some(json) = args.stage.as_deref().filter(|_| args.dev) {
        session.stage(json).map_err(io::Error::other)?;
    }
    let (legend, greeting) = session.opening();
    let (session, greeting) = at_host_time((session, greeting));
    Ok((session, legend, greeting))
}

/// What comes of the start of the game.
enum Start {
    /// The game, the legend's window, the greeting and the clock's lines of a restored one.
    Play(Box<AgentSession>, Vec<String>, Vec<String>, Vec<String>),
    /// A saved game the engine refused.
    Refused(String),
    /// She left the choice.
    Left,
}

/// The saved game of her name, else the game of the character she chooses.
fn open_session(
    stdout: &mut Stdout,
    args: &TuiArgs,
    ruleset: Arc<Ruleset>,
    ruleset_ref: RulesetRef,
    save_file: &std::path::Path,
    keeper: &Keeper,
) -> io::Result<Start> {
    let mode = match args.explore {
        true => PlayMode::Explore, // C: `-X` counts for a restored game too
        false => keeper.new_game(args.locale).0.options.playmode,
    };
    if let Some(restored) = restore_session(ruleset.clone(), &ruleset_ref, save_file, mode)? {
        return Ok(match restored {
            Ok((session, greeting, clock)) => {
                Start::Play(Box::new(session), Vec::new(), greeting, clock)
            }
            Err(message) => Start::Refused(message),
        });
    }
    let pet = args.pet.unwrap_or_default();
    let picks = Default::default();
    let mut chooser = Chooser::new(args.seed, &args.name, pet, picks, args.locale);
    let mut screen = StartScreen::new(args.explore, (ruleset, ruleset_ref), args.locale);
    if !choose(stdout, &mut chooser, &mut screen, args.locale)? {
        return Ok(Start::Left);
    }
    let (start, refused) = players_game(keeper, args, screen.explore);
    let (ruleset, ruleset_ref) = screen.rules;
    let session = chooser.into_session_with(ruleset, ruleset_ref, start);
    let session = session.ok_or_else(|| io::Error::other("no character"))?;
    let session = session.map_err(io::Error::other)?;
    let (session, legend, mut greeting) = new_session(args, session)?;
    greeting.splice(0..0, refused);
    Ok(Start::Play(Box::new(session), legend, greeting, Vec::new()))
}

/// The options of a game a player starts: the kept ones, and C's "Do you want a
/// tutorial?" where it is not set; in the explore mode when she chose it. A staged game is
/// a test's and is not asked.
// C: allmain.c maybe_do_tutorial; unixmain.c process_options (`-X`)
fn players_game(keeper: &Keeper, args: &TuiArgs, explore: bool) -> (NewGameOptions, Vec<String>) {
    let (mut start, refused) = keeper.new_game(args.locale);
    start.asks_tutorial = !(args.dev && args.stage.is_some());
    if explore {
        start.options.playmode = PlayMode::Explore;
    }
    (start, refused)
}

/// The session starts at the host's time: C says its lines of the moon and of
/// Friday the 13th after the greeting.
// C: allmain.c moveloop_preamble
fn at_host_time(
    (mut session, mut greeting): (AgentSession, Vec<String>),
) -> (AgentSession, Vec<String>) {
    greeting.extend(session.start_host_clock());
    (session, greeting)
}

/// The part of `-u Name-Rol-rac` that names her and her save.
// C: role.c plnamesuffix
fn saved_name(name: &str) -> &str {
    name.split('-').next().unwrap_or_default()
}

/// C `com_pager("legacy")`: the legend in a window of its own.
// C: allmain.c newgame
fn show_legend(stdout: &mut Stdout, app: &App, legend: &[String]) -> io::Result<()> {
    if legend.is_empty() {
        return Ok(());
    }
    modals::show_page(stdout, legend, &app.session.more_label())
}

/// The game from its opening to its end; what stderr says when the terminal is gone and
/// the game could not be saved.
fn play(
    stdout: &mut Stdout,
    app: &mut App,
    legend: &[String],
    greeting: Vec<String>,
    clock: Vec<String>,
) -> io::Result<Option<String>> {
    let played = show_legend(stdout, app, legend)
        .and_then(|()| saves::greet(stdout, app, greeting, clock))
        .and_then(|()| run(stdout, app));
    match played {
        Ok(()) => Ok(None),
        Err(e) if input::is_gone(&e) => Ok(end_after_hangup(app, &saves::data_dir()).err()),
        Err(e) => Err(e),
    }
}

/// `nethack -s`: the lines, on the terminal as it is; false when it was not asked for.
/// `--pack` before `-s` lists the record of those rules, which have their own.
// C: topten.c prscore
fn print_scores(args: &TuiArgs) -> bool {
    let Some(asked) = &args.scores else {
        return false;
    };
    let name = saved_name(&args.name);
    let dir = scores_dir(&saves::data_dir(), &load_ruleset(args).1);
    for line in endgame::asked_scores(&dir, asked, name, args.locale) {
        println!("{line}");
    }
    true
}

/// `--handbook`: the handbook alone; false when it was not asked for.
fn read_handbook(args: &TuiArgs) -> io::Result<bool> {
    let Some(words) = &args.handbook else {
        return Ok(false);
    };
    install_panic_hook();
    input::install()?;
    let mut stdout = stdout();
    let _guard = TerminalGuard::new(&mut stdout)?;
    match handbook::open(&mut stdout, &words.join(" "), args.locale) {
        Err(e) if !input::is_gone(&e) => Err(e),
        _ => Ok(true),
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let tui_args = parse_args(&args).unwrap_or_else(|msg| fail(msg));
    if print_scores(&tui_args) || read_handbook(&tui_args)? {
        return Ok(());
    }
    // a pack that will not load is told before the terminal changes
    load_ruleset(&tui_args);
    install_panic_hook();
    // Before the terminal changes: a hangup during the start-up is caught too.
    input::install()?;

    let mut farewell = None;
    let mut not_saved = None;
    let refused = {
        let mut stdout = stdout();
        let _guard = TerminalGuard::new(&mut stdout)?;
        let save_file = saves::save_path(&saves::data_dir(), saved_name(&tui_args.name));
        let mut keeper = Keeper::load(&saves::data_dir());
        let start = rules_of_game(&mut stdout, &tui_args, &save_file).and_then(|rules| {
            let Some((rules, of)) = rules else {
                return Ok(Start::Left);
            };
            open_session(&mut stdout, &tui_args, rules, of, &save_file, &keeper)
        });
        match start {
            // The terminal is gone before the game: nothing to save.
            Err(e) if input::is_gone(&e) => return Ok(()),
            Err(e) => return Err(e),
            Ok(Start::Left) => return Ok(()),
            Ok(Start::Refused(message)) => Some(message),
            Ok(Start::Play(session, legend, greeting, clock)) => {
                let mut session = *session;
                session.set_less_motion(tui_args.no_motion);
                execute!(stdout, Clear(ClearType::All))?;
                endgame::set_context(&mut session, &saves::data_dir());
                keeper.attach(&mut session);
                let mut app = App {
                    session,
                    seed: tui_args.seed,
                    message: String::new(),
                    save_file,
                    done: false,
                    farewell: None,
                    keeper,
                    clip: Default::default(),
                };
                not_saved = play(&mut stdout, &mut app, &legend, greeting, clock)?;
                farewell = app.farewell.take();
                None
            }
        }
    };
    if let Some(message) = refused.or(not_saved) {
        fail(message);
    }
    farewell.iter().for_each(|line| println!("{line}"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_session_starts_at_the_hosts_time() {
        let session = AgentSession::new(3).unwrap();
        let (session, _) = at_host_time((session, Vec::new()));
        assert!(session.world().clock.now.is_some());
    }
}
