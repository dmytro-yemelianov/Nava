//! The dumplog (C `end.c dump_everything`, then `really_done`'s lines), the
//! text [`EndSummary::dumplog`](crate::EndSummary) carries.

use nethacked_i18n::Messages;
use nethacked_sim::{EndHow, GameEnd, SimulationWorld};
use nethacked_types::{Alignment, Locale};

use crate::arms::skill_lines;
use crate::endpages::{
    conduct_page, genocided_page, lines_of_events, overview_page, vanquished_page,
};
use crate::rip::{death_text, hero_name, summary, tombstone};
use crate::session::AgentSession;
use crate::status::classic_lines;
use nethacked_sim::greeting::Greeting;
use nethacked_types::COLNO;

impl AgentSession {
    // C: end.c dump_everything, then really_done's dumplog lines
    pub(crate) fn dumplog(&mut self, end: &GameEnd) -> String {
        let attributes = self.attributes_page(end);
        let overview = overview_page(self.world_mut(), end);
        let contents = self
            .world_mut()
            .pack_contents(true)
            .into_iter()
            .flat_map(|(_, page)| page)
            .collect::<Vec<_>>();
        let w = self.world();
        let loc = w.locale;
        let mut out = vec![
            format!("NetHackED {}", env!("CARGO_PKG_VERSION")),
            String::new(),
        ];
        out.extend([self.dates(end), String::new()]);
        out.extend([self.who(), String::new()]);
        out.extend(self.screen().to_text().lines().map(str::to_string));
        out.extend(classic_lines(w, COLNO, false, false));
        out.push(String::new());
        out.extend(self.ring.all_lines());
        out.extend([
            String::new(),
            Messages::dump_heading("inventory", loc).into(),
        ]);
        out.extend(self.inventory_page(true));
        out.extend(contents);
        out.extend(attributes);
        out.push(String::new());
        out.extend(lines_of_events(vec![w.show_gamelog(true)]));
        out.push(String::new());
        out.extend(spells(w));
        out.extend(skills(w));
        out.extend(conduct_page(w));
        out.push(String::new());
        out.extend(overview);
        out.push(String::new());
        out.extend(vanquished_and_genocided(w));
        if end.how <= EndHow::Genocided {
            out.push(Messages::dump_heading("game_over", loc).into());
            let year = self.end_context.at(end).year;
            out.extend(tombstone(
                &hero_name(w),
                end.done_money,
                &death_text(w),
                year,
                loc,
            ));
            out.push(String::new());
        }
        out.extend(summary(w, end));
        let mut text = out.join("\n");
        text.push('\n');
        text
    }

    /// "Game began ..., ended ...". A host that gave no time of the start has the end's date
    /// for it, alone; the end has C's "hh:mm:ss" once a frontend gave the time.
    // C: part of end.c dump_everything
    fn dates(&self, end: &GameEnd) -> String {
        let context = self.end_context.at(end);
        let date = date_text(context.date);
        let born = self.world().progress.history.birthday;
        let began = born.map_or_else(|| date.clone(), clock_text);
        let ended = match context.time {
            Some(t) => format!(
                "{date} {:02}:{:02}:{:02}",
                t / 10_000,
                t / 100 % 100,
                t % 100
            ),
            None => date.clone(),
        };
        Messages::dump_dates(&began, &ended, self.world().locale)
    }

    /// C `dump_everything`: "%s, %s %s %s %s" (name, alignment, race, role;
    /// the generated data keeps no gender adjective).
    fn who(&self) -> String {
        let w = self.world();
        let g = Greeting::of(w);
        let align = w.arena.actors.get(w.player_id).map(|p| p.alignment);
        let align = nethacked_i18n::t_align(align.unwrap_or(Alignment::Neutral), w.locale);
        format!("{}, {} {} {}", g.name, align.to_lowercase(), g.race, g.role)
    }
}

/// Her spells, as the dump window writes `dospellmenu`'s menu: no letters, and the heading
/// without their column. Ends with a blank line.
// C: spell.c show_spells; windows.c dump_add_menu, dump_end_menu
fn spells(w: &SimulationWorld) -> Vec<String> {
    let rows = w.spell_rows();
    if rows.is_empty() {
        let none = Messages::dump_heading("no_spells", w.locale);
        return vec![none.into(), String::new()];
    }
    let heading = Messages::spell_menu_heading(w.locale);
    let mut out = vec![Messages::dump_heading("spells", w.locale).to_string()];
    out.push(format!(" {}", heading.trim_start()));
    out.extend(rows.iter().map(|row| format!(" {}", row.text)));
    out.push(String::new());
    out
}

// C: weapon.c show_skills: "Skills:", then add_skills_to_menu(win, FALSE,
// FALSE) as the dump window writes a menu (windows.c dump_add_menu: " %s"
// per line) and dump_end_menu("")'s blank line.
fn skills(w: &SimulationWorld) -> Vec<String> {
    let mut out = vec![Messages::skills_heading(w.locale).to_string()];
    out.extend(skill_lines(w).into_iter().map(|l| format!(" {}", l.text)));
    out.push(String::new());
    out
}

/// The lists of `dump_everything` whose absence it names, each with the blank
/// line after it.
// C: part of end.c dump_everything
fn vanquished_and_genocided(w: &SimulationWorld) -> Vec<String> {
    let loc = w.locale;
    let mut out = or_none(
        vanquished_page(w, true),
        w.vanquished().is_empty(),
        "no_vanquished",
        loc,
    );
    out.push(String::new());
    out.extend(or_none(
        genocided_page(w, true),
        w.num_genocides() + w.num_extinct() == 0,
        "no_genocided",
        loc,
    ));
    out.push(String::new());
    out
}

fn or_none(page: Vec<String>, none: bool, key: &str, loc: Locale) -> Vec<String> {
    if none {
        vec![Messages::dump_heading(key, loc).into()]
    } else {
        page
    }
}

/// A host's time as "yyyy-mm-dd hh:mm:ss".
fn clock_text(time: i64) -> String {
    let date = u32::try_from(nethacked_sim::calendar::yyyymmdd(time)).unwrap_or(0);
    let secs = time.rem_euclid(24 * 60 * 60);
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    format!("{} {h:02}:{m:02}:{s:02}", date_text(date))
}

/// yyyymmdd as yyyy-mm-dd.
fn date_text(date: u32) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date / 10_000,
        date / 100 % 100,
        date % 100
    )
}
