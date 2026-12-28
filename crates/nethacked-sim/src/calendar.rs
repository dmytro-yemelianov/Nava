//! The time of the real world (C `calendar.c`). The engine never reads a
//! clock: the host gives the time, as it gives the seed, and the save keeps
//! it. A world without one is at noon of a day with no moon to speak of.

use nethacked_core::inventory::EncumbranceTier;
use nethacked_i18n::Messages;
use serde::{Deserialize, Serialize};

use crate::events::GameEvent;
use crate::options::PlayMode;
use crate::world::{say, SimulationWorld};

/// C `NEW_MOON` and `FULL_MOON` (hack.h).
pub(crate) const NEW_MOON: u8 = 0;
pub(crate) const FULL_MOON: u8 = 4;
/// The phase after the new moon: no line of C asks for it.
const YOUNG_MOON: u8 = 1;
const DAY: i64 = 24 * 60 * 60;

/// The host's time, and what C keeps of it from the start of the session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// Local time as seconds since 1970-01-01 00:00 of the host's own zone
    /// (C `getlt()`).
    pub now: Option<i64>,
    /// C `flags.moonphase`: 0 is new, 4 is full.
    pub moonphase: u8,
    /// C `flags.friday13`.
    pub friday13: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Clock {
            now: None,
            moonphase: YOUNG_MOON,
            friday13: false,
        }
    }
}

/// The year, the month (1 to 12) and the day of the month of a day since
/// 1970-01-01, in the Gregorian calendar.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468; // from 0000-03-01
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, doy - (153 * mp + 2) / 5 + 1)
}

/// The date of the local time `now` as a number: 20261227.
// C: calendar.c yyyymmdd
pub fn yyyymmdd(now: i64) -> i64 {
    let (year, month, mday) = civil(now.div_euclid(DAY));
    year * 10_000 + month * 100 + mday
}

/// C `yyyymmddhhmmss(date)`: the local time `now` as fourteen digits.
// C: calendar.c yyyymmddhhmmss
pub fn yyyymmddhhmmss(now: i64) -> String {
    let secs = now.rem_euclid(DAY);
    let (hour, min, sec) = (secs / 3600, secs / 60 % 60, secs % 60);
    format!("{:08}{hour:02}{min:02}{sec:02}", yyyymmdd(now))
}

/// The day of the year, 0 for 1 January (C `tm_yday`).
fn yday(year: i64, month: i64, mday: i64) -> i64 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let before = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    before[month as usize - 1] + mday - 1 + i64::from(leap && month > 2)
}

/// The phase of the moon on a day since 1970-01-01: 0 is new, 4 is full.
// C: calendar.c phase_of_the_moon
fn phase_of_the_moon(days: i64) -> u8 {
    let (year, month, mday) = civil(days);
    let goldn = (year - 1900).rem_euclid(19) + 1;
    let mut epact = (11 * goldn + 18) % 30;
    if (epact == 25 && goldn > 11) || epact == 24 {
        epact += 1;
    }
    (((((yday(year, month, mday) + epact) * 6 + 11) % 177) / 22) & 7) as u8
}

/// Whether a day since 1970-01-01, a Thursday, is a Friday the 13th.
// C: calendar.c friday_13th
fn friday_13th(days: i64) -> bool {
    (days + 4).rem_euclid(7) == 5 && civil(days).2 == 13
}

impl Clock {
    /// The clock of a session that starts at `now`.
    pub(crate) fn starting(now: i64) -> Self {
        let days = now.div_euclid(DAY);
        Clock {
            now: Some(now),
            moonphase: phase_of_the_moon(days),
            friday13: friday_13th(days),
        }
    }

    /// The hour, 0 to 23; noon without a time.
    fn hour(&self) -> i64 {
        self.now.map_or(12, |now| now.rem_euclid(DAY) / 3600)
    }

    /// What the day gives to luck, for as long as the session lasts.
    // C: timeout.c nh_timeout, the start of `baseluck`
    pub(crate) fn luck(&self) -> i32 {
        i32::from(self.full_moon()) - i32::from(self.friday13)
    }

    /// C `flags.moonphase == FULL_MOON`.
    pub fn full_moon(&self) -> bool {
        self.moonphase == FULL_MOON
    }

    /// C `flags.moonphase == NEW_MOON`.
    pub fn new_moon(&self) -> bool {
        self.moonphase == NEW_MOON
    }
}

impl SimulationWorld {
    /// The host's time now: local seconds since 1970-01-01 00:00 of its zone.
    /// It moves the hour alone: the moon and the day are those of the start
    /// of the session, as in C.
    pub fn set_time(&mut self, now: i64) {
        self.clock.now = Some(now);
    }

    /// A session starts at `now` (see [`Self::set_time`]), a new game or a
    /// restored one: the moon and the day give their luck and their lines.
    /// What the session before had of them is taken back (save.c:142-145).
    // C: allmain.c moveloop_preamble; save.c dosave0
    pub fn start_session(&mut self, now: i64) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let new_game = self.moveloop.new_game;
        self.first_look(&mut events);
        let asks = !new_game && self.explore_deferred(&mut events);
        let before = events.len();
        self.turn_clock(Clock::starting(now), true);
        self.progress.history.urealtime.start_timing = Some(now);
        self.progress.history.birthday.get_or_insert(now);
        if self.clock.full_moon() {
            say(&mut events, Messages::full_moon_tonight(self.locale));
        } else if self.clock.new_moon() {
            say(&mut events, Messages::new_moon_tonight(self.locale));
        }
        if self.clock.friday13 {
            say(&mut events, Messages::friday_the_13th(self.locale));
        }
        events.append(&mut self.move_ctx.told.start); // the pickup of a new game
        match new_game {
            true => self.maybe_do_tutorial(&mut events),
            false => self.resume_play(&mut events),
        }
        if asks {
            self.move_ctx.told.start = events.split_off(before); // C says them after the answer
        }
        events
    }

    /// The time of the host is `clock`. The luck of the old day goes, that of its day comes: of
    /// the same day too where a `session` starts, as each step stops at the limits of Luck.
    // C: parts of save.c dosave0 and allmain.c moveloop_preamble
    pub(crate) fn turn_clock(&mut self, clock: Clock, session: bool) {
        let day = |c: &Clock| (c.full_moon(), c.friday13);
        let (old, new) = (day(&self.clock), day(&clock));
        self.clock = clock;
        if old == new && !session {
            return;
        }
        let luck = [(old.0, -1), (old.1, 1), (new.0, 1), (new.1, -1)];
        for (_, change) in luck.into_iter().filter(|(holds, _)| *holds) {
            self.change_luck(change);
        }
    }

    /// A game about to go on under a host whose options ask for `mode`: a restored game of
    /// another mode is asked about the explore mode as the session starts. One that waits at
    /// another question is not: C has no save of that.
    // C: restore.c restgamestate (`iflags.deferred_X`)
    pub fn restored_under(&mut self, mode: PlayMode) {
        let explore = mode == PlayMode::Explore && !self.discover();
        self.host.deferred_explore = explore && self.pending.is_none();
    }

    /// Whether the restored game now asks about the explore mode.
    // C: allmain.c moveloop_preamble
    fn explore_deferred(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let asks = std::mem::take(&mut self.host.deferred_explore);
        if asks {
            self.enter_explore_mode(events);
        }
        asks
    }

    /// A restored game goes on: the engraving under her, the damage of the shops, her burden,
    /// which C has forgotten to have told.
    // C: allmain.c moveloop_preamble
    fn resume_play(&mut self, events: &mut Vec<GameEvent>) {
        self.read_engr_at(self.hero_coord(), events);
        self.fix_shop_damage(events);
        self.progress.last_reported_encumbrance = EncumbranceTier::Unencumbered;
        self.encumber_msg(events);
    }

    /// C `ld()`: 29 February, by the host's date now.
    // C: mhitu.c ld
    pub(crate) fn leap_day(&self) -> bool {
        let date = self.clock.now.map(|now| civil(now.div_euclid(DAY)));
        date.is_some_and(|(_, month, mday)| (month, mday) == (2, 29))
    }

    /// C `night()`: from 22:00 to 05:59.
    // C: calendar.c night
    pub fn night(&self) -> bool {
        let hour = self.clock.hour();
        !(6..=21).contains(&hour)
    }

    /// C `midnight()`: from 0:00 to 0:59.
    // C: calendar.c midnight
    pub fn midnight(&self) -> bool {
        self.clock.hour() == 0
    }

    /// C `flags.moonphase == FULL_MOON && night()`.
    pub(crate) fn full_moon_night(&self) -> bool {
        self.clock.full_moon() && self.night()
    }
}
