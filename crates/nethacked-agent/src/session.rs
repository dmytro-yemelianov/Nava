//! Interactive agent session managing game state, stepping, and inspections.

use nethacked_data::roles::CharacterConfig;
use nethacked_i18n::Messages;
use nethacked_sim::options::{MessageShow, NewGameOptions};
use nethacked_sim::world::Stream;
use nethacked_sim::{ActionAst, Coord, GameEvent, SimulationWorld};
use nethacked_sim::{Ruleset, RulesetRef};

use crate::ending::{game_over, EndContext};
use crate::message_types::Said;
use crate::messages::{step_messages, MessageRing};
use crate::observation::{ActorObservation, GameObservation, TileInspection};
use crate::screen::{screen_of, screen_with, Screen};
use std::sync::atomic::{AtomicBool, Ordering};

mod hosted;
mod staged;
pub use hosted::RecallMark;

/// High-level session managing an interactive agent interaction.
///
/// Gameplay runs on the one core: every action reaches
/// [`SimulationWorld::step_player_action`].
pub struct AgentSession {
    world: SimulationWorld,
    pub last_events: Vec<GameEvent>,
    /// For each window of the last step, the lines of the step said before it.
    page_after: Vec<usize>,
    /// The numbers of lines of the last step after which it waits.
    pub(crate) stop_after: Vec<usize>,
    /// C `gp.prevmsg`: the line shown last.
    pub(crate) prevmsg: String,
    /// The count prefix `n` of `number_pad` was typed.
    pub(crate) counting: bool,
    /// The page of the permanent inventory window.
    pub(crate) standing_page: usize,
    /// The urgent lines of the last command.
    pub(crate) urgent_said: Vec<String>,
    /// The lines said before the prompt of the last reply, which its text begins with.
    pub(crate) asked_said: Vec<String>,
    /// [`Self::take_placed`].
    placed: Vec<(Coord, String)>,
    /// The prompt the last reply asked.
    pub(crate) shown_prompt: Option<crate::command::Prompt>,
    /// The `^P` ring: every step's lines.
    pub(crate) ring: MessageRing,
    /// The bones the host has, by `bonesid`: each file's header ([`Self::bones_changes`]).
    pub(crate) bones_held: std::collections::BTreeMap<String, String>,
    /// Year, date and record for the end of the game ([`Self::set_end_context`]).
    pub(crate) end_context: EndContext,
    /// The page of her attributes at the end of the game, and its language.
    pub(crate) end_attributes: Option<(nethacked_types::Locale, Vec<String>)>,
    /// C `gc.command_count`: the digits typed before the next command.
    pub(crate) count: u32,
    /// What [`Self::take_client_again`] gives.
    pub(crate) client_again: Option<String>,
    /// The command to ask anew, now that the armor's delay is over.
    pub(crate) after_delay: Option<crate::command::Command>,
    /// The lines of C's `xlogfile` the host keeps, and those written since.
    pub(crate) xlog: String,
    /// The command running again for the rest of its count.
    pub(crate) rerun: Option<crate::command::Command>,
    /// The `m` prefix was typed before the next command.
    pub(crate) menu_prefix: bool,
    /// The values of the options the frontend draws (`set_drawn`).
    pub(crate) drawn: Vec<(String, bool)>,
    /// The options set by name, which a reset keeps.
    pub(crate) named: crate::kept::KeptOptions,
    /// The count of the command being planned (C `gc.command_count` as
    /// `ok_to_throw` reads it): `t`'s and `f`'s `shotlimit`.
    pub(crate) prefix: u32,
    /// Dev mode: the `stage` action is allowed. Off unless a frontend turns it on.
    dev: bool,
    /// The clock follows the host's ([`Self::start_host_clock`]); otherwise
    /// only [`Self::set_time`] moves it.
    pub(crate) host_clock: bool,
    /// The last step's effects were drawn (C `tmp_at(DISP_END, 0)` lets
    /// them go): [`Self::effects`] gives them once.
    effects_drawn: AtomicBool,
    /// Her frontend asks for less motion: no effect is drawn.
    less_motion: bool,
    /// How many steps set [`Self::last_events`]: the scene tracker gives each step's effects once.
    steps: u64,
    /// What the cursor said as it ended ([`Self::said_first`]).
    pub(crate) cursor_said: Vec<String>,
}

impl AgentSession {
    pub fn new(seed: u64) -> Result<Self, String> {
        Self::from_world(SimulationWorld::new_with_seed(seed))
    }

    pub fn new_with_character(seed: u64, config: CharacterConfig) -> Result<Self, String> {
        Self::from_world(SimulationWorld::new_with_character(seed, config))
    }

    /// [`new_with_character`](Self::new_with_character) with options set for the start.
    pub fn new_with_options(
        seed: u64,
        config: CharacterConfig,
        start: NewGameOptions,
    ) -> Result<Self, String> {
        let mut stream = Stream::from(seed);
        stream.start = start;
        let (ruleset, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
        let world = SimulationWorld::new_with_character_and_ruleset(stream, config, ruleset, of);
        Self::from_world(world)
    }

    pub fn new_with_ruleset(
        seed: u64,
        config: CharacterConfig,
        rs: std::sync::Arc<nethacked_data::ruleset::Ruleset>,
        rref: nethacked_data::ruleset::RulesetRef,
    ) -> Result<Self, String> {
        Self::from_world(SimulationWorld::new_with_character_and_ruleset(
            seed, config, rs, rref,
        ))
    }

    /// The game of a chosen character on the stream the choice has left, on `rs`.
    pub fn new_with_choice(
        choice: nethacked_sim::CharacterChoice,
        rs: std::sync::Arc<nethacked_data::ruleset::Ruleset>,
        rref: nethacked_data::ruleset::RulesetRef,
    ) -> Result<Self, String> {
        let world = choice.newgame_with_ruleset(rs, rref);
        Self::new_with_world(world.ok_or("the character could not be chosen")?)
    }

    /// [`new_with_choice`](Self::new_with_choice) with options set for the start.
    pub fn new_with_choice_and_options(
        choice: nethacked_sim::CharacterChoice,
        rs: std::sync::Arc<nethacked_data::ruleset::Ruleset>,
        rref: nethacked_data::ruleset::RulesetRef,
        start: NewGameOptions,
    ) -> Result<Self, String> {
        let world = choice.newgame_with_options(rs, rref, start);
        Self::new_with_world(world.ok_or("the character could not be chosen")?)
    }

    pub(crate) fn from_world(mut world: SimulationWorld) -> Result<Self, String> {
        world.update_memory();
        // the disclosure is asked here, before the second half of the end
        world.set_end_waits(true);
        Ok(Self {
            world,
            last_events: Vec::new(),
            page_after: Vec::new(),
            stop_after: Vec::new(),
            prevmsg: String::new(),
            shown_prompt: None,
            asked_said: Vec::new(),
            placed: Vec::new(),
            urgent_said: Vec::new(),
            counting: false,
            standing_page: 0,
            ring: MessageRing::default(),
            bones_held: Default::default(),
            end_context: EndContext::default(),
            end_attributes: None,
            count: 0,
            client_again: None,
            after_delay: None,
            rerun: None,
            xlog: String::new(),
            menu_prefix: false,
            drawn: Vec::new(),
            named: Default::default(),
            prefix: 0,
            dev: false,
            host_clock: false,
            effects_drawn: AtomicBool::new(false),
            less_motion: false,
            cursor_said: Vec::new(),
            steps: 0,
        })
    }

    /// Dev mode lets the `stage` text action set up a game state; it is off
    /// by default and normal play cannot reach it.
    pub fn set_dev(&mut self, dev: bool) {
        self.dev = dev;
    }

    /// Whether dev mode is on.
    pub fn dev(&self) -> bool {
        self.dev
    }

    /// Current player coordinate, if the player actor exists.
    pub fn player_coord(&self) -> Option<Coord> {
        self.world
            .arena
            .actors
            .get(self.world.player_id)
            .map(|p| p.coord)
    }

    /// The map as the hero sees and remembers it.
    pub fn screen(&self) -> Screen {
        screen_of(&self.world)
    }

    /// What the last step drew over the map for a moment: the path of each
    /// ray and each blast, in order (`effects.rs`). They are given once: a
    /// redraw without a step draws none (C display.c `tmp_at`, `DISP_END`).
    pub fn effects(&self) -> Vec<crate::effects::ScreenEffect> {
        if self.effects_drawn.swap(true, Ordering::Relaxed) || self.less_motion {
            return Vec::new();
        }
        // what was drawn on a level she left is not drawn on the one she came to
        let left = |e: &GameEvent| matches!(e, GameEvent::LevelChanged { .. });
        let from = self.last_events.iter().rposition(left).map_or(0, |i| i + 1);
        let shown = &self.last_events[from..];
        let mut effects = crate::effects::effects_of(shown, &self.world);
        // C: display.c shieldeff draws nothing without `sparkle`
        if !self.draws("sparkle") {
            effects = self.without_shields(shown);
        }
        if crate::screen::on_rogue_level(&self.world) || !self.world.options.shows.color {
            effects.iter_mut().for_each(|e| e.uncolour());
        }
        effects
    }

    /// Whether the frontend asks for less motion: then it is given no effect, of the map or
    /// of the scene.
    pub fn set_less_motion(&mut self, less: bool) {
        self.less_motion = less;
    }

    pub(crate) fn less_motion(&self) -> bool {
        self.less_motion
    }

    fn without_shields(&self, shown: &[GameEvent]) -> Vec<crate::effects::ScreenEffect> {
        use nethacked_sim::events::BriefGlyph::Shield;
        let shield = |e: &&GameEvent| matches!(e, GameEvent::BriefDrawn { glyph: Shield, .. });
        let kept: Vec<_> = shown.iter().filter(|e| !shield(e)).cloned().collect();
        crate::effects::effects_of(&kept, &self.world)
    }

    /// The events of the step just taken, whose effects are not drawn yet. The last lines
    /// that it shows are a page of the ring.
    pub(crate) fn set_last_events(&mut self, events: Vec<GameEvent>) {
        let shown = events.into_iter().map(|event| match event {
            GameEvent::PrevMessages => GameEvent::Page {
                title: String::new(),
                lines: self.ring.lines(),
            },
            event => event,
        });
        self.last_events = shown.collect();
        self.placed.append(&mut self.world.moveloop.placed);
        self.keep_xlog();
        self.page_after.clear();
        self.stop_after.clear();
        self.effects_drawn.store(false, Ordering::Relaxed);
        self.steps += 1;
    }

    /// The number of the last step.
    pub(crate) fn steps(&self) -> u64 {
        self.steps
    }

    pub fn get_observation(&self) -> GameObservation {
        let mut observation = observe_world(&self.world, &self.last_events);
        observation.page_after.clone_from(&self.page_after);
        observation.stop_after.clone_from(&self.stop_after);
        observation
    }

    pub fn step(&mut self, action: ActionAst) -> Result<GameObservation, String> {
        self.advance(action);
        Ok(self.get_observation())
    }

    /// [`Self::step`] after C's `m` prefix: a search or a rest next to a
    /// monster is forced (do.c `cmd_safety_prevention`).
    pub fn step_menu_requested(&mut self, action: ActionAst) -> Result<GameObservation, String> {
        self.follow_clock();
        let events = self.world.step_menu_requested(action);
        self.set_last_events(events);
        let lines = self.said();
        self.remember_lines(&lines);
        Ok(self.get_observation())
    }

    /// Step the world once; return the step's lines, also kept in the ring.
    pub(crate) fn advance(&mut self, action: ActionAst) -> Vec<String> {
        if matches!(action, ActionAst::Answer(_)) && self.world.moveloop.multi > 0 {
            return self.step_through(action); // the rest of a count
        }
        let lines = self.step_lines(action);
        self.remember_lines(&lines);
        lines
    }

    /// Step the world once; return the step's lines.
    pub(crate) fn step_lines(&mut self, action: ActionAst) -> Vec<String> {
        self.follow_clock();
        let events = self.world.step_player_action(action);
        self.set_last_events(events);
        self.said()
    }

    /// The lines of the step's events; where its windows come among them is
    /// kept for the observation.
    pub(crate) fn said(&mut self) -> Vec<String> {
        let events = std::mem::take(&mut self.last_events);
        let said = self.heard(&events);
        self.remember_history(&events);
        self.last_events = events;
        self.keep_places(said)
    }

    /// Keep the lines that only `^P` tells.
    // C: putmsghistory (win/tty/topl.c tty_putmsghistory)
    pub(crate) fn remember_history(&mut self, events: &[GameEvent]) {
        for event in events {
            if let GameEvent::MsgHistory { text } = event {
                self.ring.push(text.clone());
            }
        }
    }

    /// The lines of `said`; where it has windows and stops is kept for the observation.
    pub(crate) fn keep_places(&mut self, said: Said) -> Vec<String> {
        (self.page_after, self.stop_after) = (said.pages, said.stops);
        said.lines
    }

    /// The step's `lines` with the places kept of them.
    pub(crate) fn with_places(&self, lines: Vec<String>) -> Said {
        Said {
            lines,
            pages: self.page_after.clone(),
            stops: self.stop_after.clone(),
        }
    }

    /// Keep one command's lines in the ring as C's top lines.
    pub(crate) fn remember_lines(&mut self, lines: &[String]) {
        self.ring.push_step(lines, self.world.locale);
    }

    /// C `allmain.c welcome(TRUE)`: the new game's greeting. While she may be made again
    /// there is none; it comes with the answer that keeps her. The lines of the legend, when
    /// `legacy` is set, stand before it.
    pub fn welcome(&self) -> Vec<String> {
        self.greeted(true)
    }

    pub(crate) fn greeted(&self, new_game: bool) -> Vec<String> {
        let (mut lines, greeting) = self.opening_of(new_game);
        lines.extend(greeting);
        lines
    }

    /// [`Self::welcome`] in its two windows: the legend, empty without `legacy`, and the
    /// greeting.
    pub fn opening(&self) -> (Vec<String>, Vec<String>) {
        self.opening_of(true)
    }

    fn opening_of(&self, new_game: bool) -> (Vec<String>, Vec<String>) {
        let w = &self.world;
        let events = w.welcome(new_game);
        let legend = events.iter().find_map(|e| match e {
            GameEvent::Page { lines, .. } => Some(lines.clone()),
            _ => None,
        });
        let mut greeting = step_messages(&events, w.player_id, w.locale);
        greeting.retain(|line| w.options.message_show(line, false) != MessageShow::Hide);
        (legend.unwrap_or_default(), greeting)
    }

    /// The session starts at the host's time `now`, local seconds since
    /// 1970-01-01 00:00 of its zone, in a new game or a restored one: C's
    /// lines of the moon and of Friday the 13th. A session without it is at
    /// noon; [`SimulationWorld::set_time`] moves the clock after it.
    // C: allmain.c moveloop_preamble
    pub fn start_clock(&mut self, now: i64) -> Vec<String> {
        // the legend's line stands in `^P` once the game starts
        let synopsis = self.world.legend_synopsis();
        if let Some(line) = synopsis {
            self.ring.push(line);
        }
        let events = self.world.start_session(now);
        let said = self.heard(&events); // hidden and repeated lines
        let mut lines = self.keep_places(said);
        lines.extend(self.world.here_window()); // of the first pickup, which no pline says
        lines
    }

    /// tty `defmorestr`, localized.
    pub fn more_label(&self) -> String {
        Messages::more_label(self.world.locale).into()
    }

    /// C `invent.c display_pickinv` with nothing carried.
    pub fn empty_inventory_text(&self) -> String {
        Messages::not_carrying_anything(self.world.locale).into()
    }

    /// Change the active locale for game event text and logging.
    pub fn set_locale(&mut self, locale: nethacked_types::Locale) -> Result<(), String> {
        self.world.set_locale(locale);
        Ok(())
    }

    pub fn inspect_tile(&self, x: usize, y: usize) -> Result<TileInspection, String> {
        let world = &self.world;
        let coord = Coord::new(x, y)
            .ok_or_else(|| format!("Coordinate ({x}, {y}) is outside the dungeon map"))?;
        let tile = world.level.get_tile(coord).clone();
        let occupant = world.actor_at(coord).and_then(|id| {
            world.arena.actors.get(id).map(|a| ActorObservation {
                name: a.name.clone(),
                coord: a.coord,
                hp: a.hp,
                max_hp: a.max_hp,
                is_player: id == world.player_id,
            })
        });

        Ok(TileInspection {
            coord,
            is_passable: tile.is_passable(),
            is_transparent: tile.is_transparent(),
            tile,
            occupant,
        })
    }
}

/// Build a [`GameObservation`] directly from a native world and event slice.
///
/// Oracle harnesses (arena benchmarks, golden tests) step `SimulationWorld`
/// themselves and observe through this.
pub(crate) fn observe_world(world: &SimulationWorld, last_events: &[GameEvent]) -> GameObservation {
    let player = world.arena.actors.get(world.player_id);
    let player_coord = player
        .map(|p| p.coord)
        .unwrap_or(Coord::new_unchecked(0, 0));
    let player_hp = player.map(|p| p.hp).unwrap_or(0);
    let player_max_hp = player.map(|p| p.max_hp).unwrap_or(0);
    let player_ac = player.map(|p| p.ac).unwrap_or(10);
    // C: end.c done: she is not dead for good while "Die?" waits
    let is_game_over = game_over(world) && !world.asks_die();

    let perception = world.compute_perception();
    let detected_monsters = &perception.1;

    let mut visible_actors = Vec::new();
    // the hero first, then the level's monsters as C's `fmon` has them
    let order = std::iter::once(world.player_id).chain(world.fmon());
    for (id, actor) in order.filter_map(|id| Some((id, world.arena.actors.get(id)?))) {
        // C: display.c display_monster (a disguised mimic is told by its disguise only)
        let known = id == world.player_id
            || (detected_monsters.contains(&id) && world.disguise_shown(id).is_none());
        if !actor.is_dead && known {
            visible_actors.push(ActorObservation {
                name: actor.name.clone(),
                coord: actor.coord,
                hp: actor.hp,
                max_hp: actor.max_hp,
                is_player: id == world.player_id,
            });
        }
    }

    GameObservation {
        turn: world.scheduler.turn,
        depth: world.shown_level(),
        player_coord,
        player_hp,
        player_max_hp,
        player_ac,
        player_nutrition: world.player_nutrition,
        player_pw: world.player_pw,
        player_max_pw: world.player_max_pw,
        player_gold: world.player_gold,
        visible_actors,
        ascii_map: screen_with(world, perception).to_text(),
        last_events: last_events.to_vec(),
        is_game_over,
        pages: crate::observation::pages_of(last_events, world.locale),
        page_after: Vec::new(),
        stop_after: Vec::new(),
        question: world.pending_question().map(Box::new),
    }
}
