//! How a game greets the hero (C allmain.c `welcome`).

use nethacked_data::roles::{race_stats, role_stats};
use nethacked_i18n::role_choice::role_title;
use nethacked_i18n::{DebugLine, Locale, Messages};
use nethacked_types::Alignment;

use crate::events::GameEvent;
use crate::gods::{A_CURRENT, A_ORIGINAL};
use crate::world::{say, SimulationWorld};

/// The words C's greetings name the hero by.
pub struct Greeting<'a> {
    /// C `Hello()`.
    pub hello: &'static str,
    pub name: &'a str,
    /// C `urace.adj` (Ukrainian names the race by its noun).
    pub race: String,
    /// C `urole.name.f` for a female hero when the role has one, else `name.m`.
    pub role: String,
    /// C `genders[currentgend].adj` where `welcome(TRUE)` names it: a role
    /// with no female name that allows both genders; else `None`.
    pub female: Option<bool>,
}

impl<'a> Greeting<'a> {
    /// The hero in her innate form.
    // C: part of allmain.c welcome
    pub fn of(w: &'a SimulationWorld) -> Self {
        let loc = w.locale;
        let player = w.arena.actors.get(w.player_id);
        let race = race_stats(w.hero_race);
        let female = w.innate_female();
        let role = role_stats(w.role_name());
        let female_name = role.and_then(|r| r.name_female);
        let role_name = female_name.filter(|_| female).unwrap_or(w.role_name());
        let named = role.is_some_and(|r| r.name_female.is_none() && r.both_genders);
        Self {
            hello: Messages::hello(w.role_name(), loc),
            name: player.map_or("", |p| p.name.as_str()),
            race: match loc {
                Locale::En => race.adjective.into(),
                Locale::Uk => Messages::race_of(race.noun, female),
            },
            role: role_title(role_name, loc),
            female: named.then_some(female),
        }
    }
}

impl SimulationWorld {
    /// The first lines of a session: of a new game, or of a restored one. A new
    /// hero who may still be made again is not greeted yet.
    // C: allmain.c welcome; the legacy text of newgame before it
    pub fn welcome(&self, new_game: bool) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if new_game {
            if self.rerolling() {
                return events;
            }
            if !self.move_ctx.legend.is_empty() {
                events.push(GameEvent::Page {
                    title: String::new(),
                    lines: self.legend_lines(),
                });
            }
        } else if let Some(how) = self.doomed_inside() {
            // death via self-genocide is pending
            say(
                &mut events,
                &Messages::back_but_dead_inside(how, self.locale),
            );
            return events;
        }
        if self.hallucination() {
            say(&mut events, Messages::filmed_undead_audience(self.locale));
        }
        match new_game {
            true => {
                say(&mut events, &self.greets_new());
                self.wd_message(&mut events);
            }
            false => self.greets_back(&mut events),
        }
        events
    }

    /// C says it after the new game's welcome, and after the whole of a restore.
    // C: unixmain.c wd_message
    pub fn wd_message(&self, events: &mut Vec<GameEvent>) {
        if self.host.debug_refused {
            for line in Messages::no_debug_mode(self.locale) {
                say(events, line);
            }
        } else if self.discover() {
            say(events, DebugLine::NonScoring.text(self.locale));
        }
    }

    /// The game asked for the debug mode and was begun in the explore mode instead:
    /// [`Self::wd_message`] says so.
    // C: unixmain.c authorize_wizard_mode (`iflags.wiz_error_flag`)
    pub fn debug_was_refused(&mut self) {
        self.host.debug_refused = true;
    }

    fn greets_new(&self) -> String {
        let g = Greeting::of(self);
        let align = self.gods.ualignbase[A_CURRENT];
        let (race, role) = (&g.race, &g.role);
        Messages::welcome_new_game(g.hello, g.name, align, g.female, race, role, self.locale)
    }

    /// The restored hero's alignment is told only if she was converted or is adrift from
    /// her own, and her sex only if it has changed.
    // C: allmain.c welcome
    fn greets_back(&self, events: &mut Vec<GameEvent>) {
        let g = Greeting::of(self);
        let base = self.gods.ualignbase;
        let own = self.hero_alignment();
        let adrift = own != base[A_CURRENT];
        let told = base[A_ORIGINAL] != base[A_CURRENT] || adrift;
        let align: Option<(bool, Alignment)> = told.then_some((adrift, own));
        let female = self.innate_female();
        let one_name = role_stats(self.role_name()).is_none_or(|r| r.name_female.is_none());
        let changed = one_name && female != self.progress.history.started_female;
        let sex = changed.then_some(female);
        let line =
            Messages::welcome_back(g.hello, g.name, (align, sex), &g.race, &g.role, self.locale);
        say(events, &line);
        // in Gehennom the same hot or smoky message as when she first entered it
        self.hellish_smoke_mesg(events);
        if let Some(line) = self.level_annotation() {
            say(events, &line);
        }
    }
}
