//! M8c O2: the scenes of `tests/oracle/traces/end`, replayed. The engine's replay plays
//! each command; the one that ends the game goes on here, where the disclosure is: its
//! questions, pages and lines are compared with C's. A table for each card,
//! `tests/oracle/magic/M8c-<card>.tsv`, holds how far each scene gets.
//!
//! `BLESS_END_REPLAYS=1` writes the tables anew; `SHOW_END_REPLAY=<scene>,...` prints
//! the differences.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use nethacked_agent::{messages_for, AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_arena::{ItemLocation, ObjState};
use nethacked_data::{create_item_record, ItemKindId};
use nethacked_i18n::Messages;
use nethacked_replay::{self as oracle, DiffKind, Trace, TraceEvent, TurnReport};
use nethacked_sim::topten::record_line;
use nethacked_sim::{Buc, GameEvent, SimulationWorld};
use nethacked_types::{Coord, Locale};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/oracle");

/// The card a scene checks, by the first word of its name.
fn card_of(name: &str) -> &'static str {
    match name.split('-').next().unwrap_or_default() {
        "en" | "a2" | "e1" => "M8c-E1",
        "bn" => "M8c-B1",
        "bf" => "M8c-B2",
        "sc" => "M8c-E2",
        "ex" | "tu" => "M8c-T1",
        "me" => "M8c-M1",
        "am" => "M8c-R2",
        other => panic!("{name}: no card for {other}"),
    }
}

/// The scenes: those of `traces/end`, and the seven of card M8a whose last command ends the
/// game: the lists of the end (A2) and her attributes at it (E1).
fn scenes() -> Vec<String> {
    let dir = std::fs::read_dir(format!("{ROOT}/traces/end")).expect("the traces");
    let mut names: Vec<String> = dir
        .filter_map(|entry| {
            let file = entry.expect("an entry").file_name();
            let name = file.to_str()?.strip_suffix(".trace")?;
            Some(name.to_string())
        })
        .collect();
    names.extend(["a", "a-esc", "n", "q", "y"].map(|how| format!("a2-end-disclose-{how}")));
    names.extend(["e1-final", "e1-final-normal"].map(String::from));
    names.sort();
    names
}

fn load(name: &str) -> Trace {
    match name.starts_with("a2-") || name.starts_with("e1-") {
        true => oracle::load(name),
        false => oracle::load(&format!("end/{name}")),
    }
}

/// The number of the header's `key`.
fn number(t: &Trace, key: &str) -> Option<i64> {
    t.header.get(key).and_then(|v| v.parse().ok())
}

/// The first line that differs, C's and Rust's.
fn first_difference(what: &str, c: &[String], rust: &[String]) -> Option<String> {
    let at = (0..c.len().max(rust.len())).find(|&i| c.get(i) != rust.get(i))?;
    Some(format!(
        "{what} {at}: C {:?}, Rust {:?}",
        c.get(at),
        rust.get(at)
    ))
}

/// The answer C's `key` gives the prompt `kind`.
fn answer(kind: &PromptKind, key: &str) -> Option<Answer> {
    if key.ends_with(" \\e") {
        return Some(Answer::Cancel);
    }
    let PromptKind::Menu { items, .. } = kind else {
        let c = key.strip_prefix("yn ")?.chars().next()?;
        return Some(Answer::YesNo(c));
    };
    let letter = key.strip_prefix("pick ")?;
    let row = items.iter().position(|i| i.keys == letter);
    Some(Answer::Menu(row.into_iter().collect()))
}

/// What the disclosure asked and showed, given C's answers.
#[derive(Default)]
struct Shown {
    lines: Vec<String>,
    asks: Vec<String>,
    /// The extended line of the game.
    xlog: String,
}

/// The page `lines` shown for the question `asked`, as C's trace has the windows: a row
/// of the inventory's menu has no letter, and the overview's menu no title.
fn as_traced(mut lines: Vec<String>, asked: Option<&String>) -> Vec<String> {
    let is = |key| asked.is_some_and(|q| q == Messages::disclose_question(key, Locale::En));
    // her pack is first, where its question may not be asked
    let taken = [false, true].map(|quit| Messages::what_you_had(quit, Locale::En));
    if asked.is_none_or(|q| taken.contains(&q.as_str())) || is('i') {
        return lines.into_iter().map(without_letter).collect();
    }
    if is('o') && lines.first().is_some_and(String::is_empty) {
        lines.remove(0);
    }
    lines
}

/// A row of the inventory without its letter.
fn without_letter(row: String) -> String {
    match row.split_once(" - ") {
        Some((letter, text)) if letter.chars().count() == 1 => text.to_string(),
        _ => row,
    }
}

/// Asks the disclosure with C's answers `keys`, one for each question, until it ends or
/// a question has none.
fn disclose(s: &mut AgentSession, mut keys: VecDeque<Option<String>>) -> Result<Shown, String> {
    let mut shown = Shown::default();
    let mut answers = Vec::new();
    let mut said = false;
    loop {
        let reply = s.command(Command::Disclose, &answers);
        // the second half of the end runs once, after the last answer
        if !said && !s.last_events.is_empty() {
            shown.lines.extend(messages_for(&s.last_events, Locale::En));
            shown.xlog = xlog_of(&s.last_events);
            said = true;
        }
        let prompt = match reply {
            Reply::Ask(prompt) => prompt,
            Reply::Ended(end) => {
                shown.lines.extend(end.lines);
                return Ok(shown);
            }
            other => return Err(format!("the disclosure answers {other:?}")),
        };
        if let PromptKind::Page { lines } = prompt.kind {
            // only the pages of the question itself: the end window and the score list, which
            // begin with a blank line too, follow the second half
            let over = s.world().end_is_over();
            let lines = match over {
                true => lines,
                false => as_traced(lines, shown.asks.last()),
            };
            shown.lines.extend(lines);
            answers.push(Answer::Cancel);
            continue;
        }
        // C's menu of the order is asked like a question, by its title
        shown.asks.push(prompt.text.trim_end().to_string());
        let key = keys.pop_front().flatten();
        let given = match (&prompt.kind, key) {
            // a menu closed without a pick
            (PromptKind::Menu { items, .. }, key) => {
                shown.lines.extend(items.iter().map(|i| i.text.clone()));
                match key {
                    Some(key) => answer(&prompt.kind, &key),
                    None => Some(Answer::Menu(Vec::new())),
                }
            }
            (_, Some(key)) => answer(&prompt.kind, &key),
            (_, None) => return Ok(shown),
        };
        answers.push(given.ok_or_else(|| format!("no key answers {:?}", prompt.text))?);
    }
}

/// The extended line that `events` give the host.
fn xlog_of(events: &[GameEvent]) -> String {
    let xlog = events.iter().find_map(|e| match e {
        GameEvent::GameEnded { xlog } => Some(xlog.trim_end().to_string()),
        _ => None,
    });
    xlog.unwrap_or_default()
}

/// The difference between the files C left, its record and its extended line, and the
/// engine's.
fn files_differ(t: &Trace, w: &SimulationWorld, xlog: &str) -> Option<String> {
    let fields = |line: &str| line.split('\t').map(String::from).collect::<Vec<_>>();
    let c = t.header.get("xlog-1")?; // the older traces do not have C's files
    let record = oracle::record_after(t);
    let ours: Vec<String> = w
        .scores()
        .iter()
        .map(|e| record_line(e).trim_end().to_string())
        .collect();
    first_difference("xlog field", &fields(c), &fields(xlog))
        .or_else(|| first_difference("record line", &record, &ours))
}

/// Plays the rest of the command that ended the game of `t` on `w`, whose end waits, and
/// compares what it asked and said, then its record and extended line and the bones kept.
fn end_of_game(
    t: &Trace,
    w: &mut SimulationWorld,
    told: &[String],
    events: &[TraceEvent],
) -> Option<(DiffKind, String)> {
    let c = oracle::end_log(events);
    let now = number(t, "now").unwrap_or_default();
    let date = nethacked_sim::calendar::yyyymmdd(now);
    let mut s = AgentSession::new_with_world(w.clone()).expect("a session");
    s.set_end_context((date / 10_000) as i32, date as u32, w.scores().to_vec());
    let shown = disclose(&mut s, c.answers.iter().cloned().collect());
    *w = s.world().clone();
    let shown = match shown {
        Ok(shown) => shown,
        Err(why) => return Some((DiffKind::Message, why)),
    };
    let lines = oracle::compared_lines(&[told, &shown.lines].concat());
    let said = first_difference("question", &c.asks, &shown.asks)
        .or_else(|| first_difference("line", &c.lines, &lines))
        .or_else(|| files_differ(t, w, &shown.xlog));
    if let Some(text) = said {
        return Some((DiffKind::Message, text));
    }
    oracle::bones_saved_diff(w, t).map(|text| (DiffKind::Object, text))
}

/// A scene's row: `whole` and the commands that agreed, else what it stops at and the command.
fn outcome(report: &TurnReport) -> String {
    if let Some(d) = &report.difference {
        return match d.stub {
            Some(stub) => format!("stub {stub}\t{}", d.command),
            None => format!("differs {:?}\t{}", d.kind, d.command),
        };
    }
    if let Some(why) = &report.stopped {
        return format!("unplayed {why}");
    }
    format!("whole\t{}", report.agreed)
}

/// The trace does not tell what lies under the floor: the object of the scenario
/// (scripts/oracle/scenarios/me-buried.lua), with the id C gave it.
fn bury_its_dagger(w: &mut SimulationWorld) {
    let place = ItemLocation::Buried(Coord::new_unchecked(11, 5));
    let mut dagger = create_item_record(ItemKindId::DAGGER, place, Buc::Uncursed);
    dagger.obj = ObjState {
        o_id: 65,
        age: 1,
        known: false,
        dknown: false,
        bknown: false,
        rknown: false,
        cknown: false,
        lknown: false,
        ..Default::default()
    };
    w.arena.spawn_item(dagger);
}

fn replay(name: &str) -> String {
    let t = load(name);
    let bones = t.header.get("bones-from").map(|source| load(source));
    let ending = |w: &mut SimulationWorld, told: &[String], events: &[TraceEvent]| {
        end_of_game(&t, w, told, events)
    };
    let prepare = |w: &mut SimulationWorld| {
        oracle::ready_end(w, &t, bones.as_ref());
        if name == "me-buried" {
            bury_its_dagger(w);
        }
    };
    let report = oracle::replay_turns_ending(&t, prepare, &ending);
    if std::env::var_os("SHOW_END_REPLAY").is_some() {
        println!("{name}: {}", report.summary());
    }
    outcome(&report)
}

/// The row of each scene, by card.
fn replay_all(names: &[String]) -> BTreeMap<&'static str, BTreeMap<String, String>> {
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(BTreeMap::<_, BTreeMap<_, _>>::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some(name) = names.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let row = replay(name);
                    let mut rows = rows.lock().expect("no panic held it");
                    rows.entry(card_of(name))
                        .or_default()
                        .insert(name.clone(), row);
                }
            });
        }
    });
    rows.into_inner().expect("no panic held it")
}

#[test]
fn every_end_trace_replays_as_far_as_its_table_says() {
    if let Ok(names) = std::env::var("SHOW_END_REPLAY") {
        for name in names.split(',') {
            println!("{name}: {}", replay(name));
        }
        return;
    }
    let bless = std::env::var_os("BLESS_END_REPLAYS").is_some();
    let mut wrong = Vec::new();
    for (card, rows) in replay_all(&scenes()) {
        let path = format!("{ROOT}/magic/{card}.tsv");
        let text: String = (rows.iter())
            .map(|(name, row)| format!("{name}\t{row}\n"))
            .collect();
        if bless {
            std::fs::write(&path, &text).expect("the table");
            continue;
        }
        let want = std::fs::read_to_string(&path).unwrap_or_default();
        if want != text {
            let new = text.lines().filter(|l| !want.lines().any(|w| w == *l));
            wrong.extend(new.map(|l| format!("{card} now: {l}")));
            wrong.push(format!("{card}.tsv differs"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The file the loader makes of a source scene holds the level C kept: the check of the
/// bones an end leaves, which `bn-*` rows reach once the engine keeps them.
#[test]
fn the_bones_given_are_the_level_c_kept() {
    let mut sources: Vec<String> = scenes()
        .iter()
        .filter_map(|name| load(name).header.get("bones-from").cloned())
        .collect();
    sources.sort();
    sources.dedup();
    assert!(!sources.is_empty());
    for name in sources {
        let t = load(&name);
        let mut w = oracle::world_from_trace(&t);
        assert!(
            oracle::bones_saved_diff(&w, &t).is_some(),
            "{name}: none yet"
        );
        oracle::ready_end(&mut w, &t, Some(&t));
        assert_eq!(oracle::bones_saved_diff(&w, &t), None, "{name}");
    }
}
