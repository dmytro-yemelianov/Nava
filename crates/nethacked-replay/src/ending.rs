//! What a replay of an end needs beyond the trace's own lines: the record and the bones
//! the host gives, C's end questions, and the level C keeps in its bones file.

use nethacked_arena::{ActorId, DLevel, ItemId, ItemLocation};
use nethacked_data::achievements::{ACH_AMUL, ACH_ASTR, ACH_ENDG};
use nethacked_data::ItemKindId as K;
use nethacked_dungeon::level::Cemetery;
use nethacked_i18n::{Locale, Messages};
use nethacked_sim::replay_access::{TimersAccess, WorldAccess};
use nethacked_types::Coord;

use super::calls::{DiffKind, Touched};
use super::compare::compare_state;
use super::loader::{scenario_file, script_of, Loader};
use super::objects::spawn_chain;
use super::state::StateLine;
use super::turns::pages::compared;
use super::turns::replies::without_debug;
use super::{Trace, TraceEvent};
use nethacked_sim::calendar::yyyymmddhhmmss;
use nethacked_sim::options::PlayMode;
use nethacked_sim::world::SimulationWorld;

/// Whether `q` is one of the questions of C's disclosure.
// C: end.c disclose
pub fn is_end_question(q: &str) -> bool {
    let q = q.trim_end();
    let either = [false, true];
    let lists = ['i', 'a', 'v', 'o'].map(|key| Messages::disclose_question(key, Locale::En));
    lists.contains(&q)
        || either.iter().any(|&a| {
            q == Messages::conduct_question(a, Locale::En)
                || q == Messages::what_you_had(a, Locale::En)
                || either
                    .iter()
                    .any(|&b| q == Messages::genocided_question(a, b, Locale::En))
        })
}

/// Whether `q` is the question to C's developers after a quit in debug mode, which the engine's
/// `done2` leaves out.
// C: end.c done2
pub(super) fn is_dump_core(q: &str) -> bool {
    q.trim_end() == "Dump core?"
}

/// What C wrote in a command that ended the game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EndLog {
    /// Every message and every line of a window, those that are compared.
    pub lines: Vec<String>,
    /// The disclosure's questions, from the first one on.
    pub asks: Vec<String>,
    /// The key that answered each: `yn x`, `pick x`; none for a menu left alone and
    /// for the question at which the log ends.
    pub answers: Vec<Option<String>>,
}

impl EndLog {
    /// Whether the last answer ended the disclosure (C `done_stopprint`).
    fn stopped(&self) -> bool {
        // Escape is `q` at these questions (C win/tty/topl.c tty_yn_function)
        let last = self.answers.last().and_then(Option::as_deref);
        matches!(last, Some("yn q" | "yn \\e"))
    }
}

/// C's question of the debug mode after the disclosure.
// C: end.c really_done
pub(super) const SAVE_BONES: &str = "Save bones?";

/// Reads C's events of the command that ended the game.
pub fn end_log(events: &[TraceEvent]) -> EndLog {
    let mut log = EndLog::default();
    let mut lines = Vec::new();
    for e in events {
        match e {
            TraceEvent::Msg(m) => lines.push(without_debug(m)),
            // the stone and the score list go into their windows after an answer that ended the
            // disclosure too, but C does not display them
            // C: end.c really_done; topten.c topten
            TraceEvent::Win(_) if log.stopped() => {}
            TraceEvent::Win(m) | TraceEvent::Menu(m) => lines.push(m.clone()),
            TraceEvent::Ask(q) if is_dump_core(q) => {}
            // decided: the debug mode here makes no bones
            TraceEvent::Ask(q) if q.trim_end() == SAVE_BONES => {}
            TraceEvent::Ask(q) if !log.asks.is_empty() || is_end_question(q) => {
                log.asks.push(q.trim_end().to_string());
                log.answers.push(None);
            }
            TraceEvent::Cmd(c) => {
                if let Some(answer @ None) = log.answers.last_mut() {
                    *answer = Some(c.clone());
                }
            }
            _ => {}
        }
    }
    log.lines = compared_lines(&lines);
    log
}

/// The lines of `lines` that a replay compares, without what trails them.
pub fn compared_lines(lines: &[String]) -> Vec<String> {
    let lines = lines.iter().map(|l| l.trim_end());
    lines.filter(|l| compared(l)).map(String::from).collect()
}

/// Completes the world a replay made: the end waits for the disclosure's answers, the
/// scene's play mode, the record its game begins with and the bones that the trace `bones`
/// left.
pub fn ready_end(w: &mut SimulationWorld, t: &Trace, bones: Option<&Trace>) {
    w.set_end_waits(true);
    // C's `vitals` lines give every species born a count of its dead, 0 among them; the
    // engine keeps those that died
    w.ending.died.retain(|_, dead| *dead > 0);
    let scenario = t.header.get("scenario").map_or("", String::as_str);
    let script = script_of(scenario);
    levels_seen(w, &script, &scenario_file(scenario, "lua"));
    deeds_before(w, &script);
    // the kit's clock stands still: the game began at the time of its end
    w.progress.history.birthday = t.header.get("now").and_then(|now| now.parse().ok());
    if script.lines().any(|l| l.trim() == "@playmode explore") {
        w.play_mode = PlayMode::Explore;
    }
    // no line of the trace tells of the question that C asks before the first command, nor of
    // what the preamble did before it: a fedora's luck, her movement
    // C: allmain.c moveloop_preamble
    if script.lines().any(|l| l.trim() == "@asktutorial") {
        w.scheduler.hero_energy = nethacked_core::energy::NORMAL_SPEED;
        w.set_wear(None, &mut Vec::new());
        if w.find_mapseen(w.u_uz()).is_none() {
            w.init_mapseen(w.u_uz()); // of `mklev`
        }
        w.ask_tutorial(false);
    }
    w.set_scores(nethacked_sim::topten::parse_record(&record_before(t)));
    if let Some(source) = bones {
        give_bones_of(w, source);
    }
}

/// The text of the record that the scene's game begins with (`@record`), empty without one. The
/// kit writes its own uid for `@UID@`, and 0 in the header.
fn record_before(t: &Trace) -> String {
    let Some(name) = t.header.get("record-from") else {
        return String::new();
    };
    let text = scenario_file(
        &format!("records/{}", name.trim_end_matches(".record")),
        "record",
    );
    text.replace("@UID@", "0")
}

/// The lines of C's record after the game, of the header's `record-N`.
pub fn record_after(t: &Trace) -> Vec<String> {
    let lines = (1..).map_while(|n| t.header.get(&format!("record-{n}")));
    lines.cloned().collect()
}

/// What the scene did before its state was written, which no line of the state tells: the
/// pet it began with or rides, the artifacts it gave her, the arrival on the Planes and the Amulet.
// C: dog.c initedog; do.c goto_level; invent.c addinv_core1
fn deeds_before(w: &mut SimulationWorld, script: &str) {
    let tamed = |l: &str| l.starts_with("@pet ") || l.starts_with("set ride ");
    if w.conducts.pets == 0 && script.lines().any(|l| tamed(l.trim())) {
        w.conducts.pets = 1;
    }
    // her setup makes a named artifact as a wish does (C: objnam.c readobjnam)
    let artifacts = w.invent().into_iter().filter(|&o| w.oartifact(o).is_some());
    let artifacts = artifacts.count() as u64;
    if w.conducts.wisharti == 0 {
        w.conducts.wisharti = artifacts.try_into().unwrap_or_default();
    }
    let (here, astral) = (w.u_uz(), w.dungeon.topology.astral_level);
    if astral.dnum != 0 && here.dnum == astral.dnum {
        w.record_achievement(ACH_ENDG as i8);
        if here == astral {
            w.record_achievement(ACH_ASTR as i8);
        }
    }
    if w.invent()
        .iter()
        .any(|&o| w.otyp(o) == Some(K::AMULET_OF_YENDOR))
    {
        w.record_achievement(ACH_AMUL as i8);
    }
}

/// The levels of the overview, which no line tells: the first one, and hers when a `^V` took
/// her there. A scene that makes its level anew has it forgotten.
// C: mklev.c mklev (init_mapseen); cmd.c makemap_prepost (rm_mapseen)
fn levels_seen(w: &mut SimulationWorld, script: &str, lua: &str) {
    if !w.dungeon.mapseen.is_empty() {
        return;
    }
    let (first, here) = (DLevel { dnum: 0, dlevel: 1 }, w.u_uz());
    let steps = || script.lines().map(str::trim);
    let anew = ["--@include", "des.reset_level"]
        .iter()
        .any(|s| lua.contains(s));
    let setup = steps().position(|l| l == "setup");
    let went = steps().position(|l| l == "key ^V");
    let before = went.is_some() && went < setup;
    if !anew || before {
        w.init_mapseen(first);
    }
    if here != first && !(anew && before) {
        w.init_mapseen(here);
    }
}

/// The `bonesid` of the file the scene left, of C's name `bon<id>.Z`.
fn bones_left(t: &Trace) -> Option<&str> {
    let name = t.header.get("bones-left")?.strip_prefix("bon")?;
    Some(name.strip_suffix(".Z").unwrap_or(name))
}

/// The `level buried` line of a bones block, which the loader of a turn's blocks leaves to
/// the level replays.
// C: scripts/oracle/orclevel.h orc_buried
fn bury(loader: &mut Loader, block: &[TraceEvent]) {
    for e in block {
        let TraceEvent::State { tag, text } = e else {
            continue;
        };
        let Some(list) = text.strip_prefix("buried ").filter(|_| tag == "level") else {
            continue;
        };
        let line = StateLine::parse("level", list).unwrap_or_else(|m| panic!("buried: {m}"));
        let list = line.fields.get("list").and_then(|v| v.as_array());
        // the block does not say where each lies
        let at = ItemLocation::Buried(Coord::new_unchecked(1, 0));
        let list = list.cloned().unwrap_or_default();
        spawn_chain(&mut loader.world, &list, &at, &mut loader.skipped);
    }
}

/// The level as C's `savebones` kept it in the trace, and what its lines name.
// C: bones.c savebones
fn saved_level(t: &Trace) -> Option<(Loader, Touched)> {
    let marks = |tag: &str| {
        t.events.iter().position(
            |e| matches!(e, TraceEvent::State { tag: of, text } if of == tag && text == "bones saved"),
        )
    };
    let (from, to) = (marks("call")?, marks("ret")?);
    let mut loader = Loader::new(t);
    let mut touched = Touched::default();
    for e in &t.events[from + 1..to] {
        if let Some(line) = loader.apply_event(e) {
            touched.note(&line);
        }
    }
    loader.end_group();
    bury(&mut loader, &t.events[from + 1..to]);
    // C's level has no hero: her line is not the level's
    (touched.hero, loader.hero) = (false, Default::default());
    Some((loader, touched))
}

/// The dead hero of `source` in the cemetery of the level, which no line of the state
/// tells: C's own `xlogfile` line of that death has the same words.
// C: bones.c savebones, topten.c writexlentry
fn buried(source: &Trace, at: (i16, i16)) -> Cemetery {
    let xlog = source.header.get("xlog-1").expect("the line of the death");
    let field = |key: &str| {
        let mut fields = xlog.split('\t').filter_map(|f| f.split_once('='));
        let found = fields.find(|(k, _)| *k == key);
        found.map_or("", |(_, value)| value)
    };
    let who = ["name", "role", "race", "gender", "align"].map(field);
    Cemetery {
        who: who.join("-"),
        how: field("death").into(),
        when: yyyymmddhhmmss(field("endtime").parse().unwrap_or_default()),
        frpx: at.0 as u8,
        frpy: at.1 as u8,
        bonesknown: false,
    }
}

/// Puts into `w`'s bones store the file that C made in `source`, in the engine's format.
fn give_bones_of(w: &mut SimulationWorld, source: &Trace) {
    let (Some(bonesid), Some((loader, _))) = (bones_left(source), saved_level(source)) else {
        panic!("a bones source with no saved level");
    };
    let mut body = loader.world.bones_body();
    let died = &loader.world.plight; // the hero is no longer on the map
    body.level.level.bonesinfo = vec![buried(source, (died.ux0, died.uy0))];
    assert!(w.keep_bones(bonesid, &body, &mut Vec::new()), "{bonesid}");
}

/// The difference between the level of the bones file that the world holds after an end
/// and the one C kept, if C kept one.
pub fn bones_saved_diff(w: &SimulationWorld, t: &Trace) -> Option<String> {
    let (loader, touched) = saved_level(t)?;
    let bonesid = bones_left(t)?;
    let mut got = w.clone();
    let mut body = match got.open_bones(bonesid, &mut Vec::new()) {
        Ok(Some(body)) => body,
        _ => return Some(format!("C keeps the bones {bonesid}, Rust none")),
    };
    got.hero.mount = None; // her steed goes with the level, not with her
    got.pack_current_level(&[] as &[ActorId]);
    got.worms = body.worms;
    let (branch, depth) = (got.current_branch, got.depth);
    // the file's timers go by its items' old names, which the level's return renames
    let items: Vec<ItemId> = body.level.items.iter().map(|(id, _)| *id).collect();
    got.object_timers = Default::default();
    for timer in body.timers {
        got.object_timers.insert(timer);
    }
    got.cache_object_timers(branch, depth, &items);
    let uz = got.u_uz();
    nethacked_sim::replay_access::shift_ways(&mut body.level.level, uz.dnum, uz.dlevel);
    got.restore_stored_level(branch, depth, body.level);
    // what C's own lines say of the level and no world of the loader holds
    let unheld = compare_state(&loader.world, &loader, &touched);
    let mut diffs = compare_state(&got, &loader, &touched).into_iter();
    // births and deaths are the game's, not the level's
    let first = diffs.find(|d| d.kind != DiffKind::Vitals && !unheld.contains(d));
    first.map(|d| format!("bones {bonesid}: {}", d.text))
}
