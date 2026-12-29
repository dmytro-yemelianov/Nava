//! The quest's texts in the language of the session: the English text is C's
//! pick, and the translation is found where it was found.

use std::borrow::Cow;

use nethacked_data::role_tables::{rank_of, role_stats};
use nethacked_i18n::quest::{self, Facts};
use nethacked_types::{Alignment, Locale};

use super::{made_synopsis, QuestText};
use crate::peace::alignment_type;
use crate::world::SimulationWorld;
use nethacked_core::QUEST_MIN_LEVEL;

/// What is told of a text: its words and its line for `^P`, each with
/// whether it is Ukrainian.
pub(super) struct Said<'a> {
    pub text: Cow<'a, str>,
    pub uk: bool,
    pub synopsis: Option<(Cow<'a, str>, bool)>,
}

impl SimulationWorld {
    /// The words of `told` in the session's language; English where there is
    /// no translation.
    pub(super) fn said<'a>(&self, told: &'a QuestText) -> Said<'a> {
        let (section, id, number) = &told.found;
        let entry = (self.locale == Locale::Uk)
            .then(|| quest::entry(section, id, *number))
            .flatten();
        let uk = entry.is_some();
        let own = entry.as_ref().and_then(|e| e.synopsis);
        let text = match entry {
            Some(e) => Cow::Owned(e.text),
            None => Cow::Borrowed(told.text.as_str()),
        };
        let synopsis = told.synopsis.as_deref().map(|english| match own {
            _ if told.made && uk => (Cow::Owned(made_uk(&text)), true),
            Some(own) => (Cow::Borrowed(own), true),
            None => (Cow::Borrowed(english), false),
        });
        Said { text, uk, synopsis }
    }

    /// One line converted: C's `%` codes, or the translation's braces.
    pub(super) fn convert_in(&self, line: &str, uk: bool) -> String {
        match uk {
            true => quest::render(line, &self.quest_facts()),
            false => self.convert_line(line),
        }
    }

    /// An arrival message of a level in the session's language.
    pub(super) fn arrival_line<'a>(&self, line: &'a str) -> (&'a str, bool) {
        let uk = (self.locale == Locale::Uk)
            .then(|| quest::arrival_uk(line))
            .flatten();
        uk.map_or((line, false), |uk| (uk, true))
    }

    /// The legend of the Amulet in the session's language: the English lines
    /// of `newgame`, or the translation of the same text. No draw is made.
    // C: allmain.c newgame
    pub(crate) fn legend_lines(&self) -> Vec<String> {
        let pauper = self.progress.history.roleplay.pauper;
        let id = if pauper { "pauper_legacy" } else { "legacy" };
        let entry = (self.locale == Locale::Uk)
            .then(|| quest::entry("common", id, None))
            .flatten();
        match entry {
            Some(e) => self.page_lines(&e.text, true),
            None => self.move_ctx.legend.clone(),
        }
    }

    /// The line of the legend for `^P`, in the session's language; `None` without one.
    // C: questpgr.c com_pager_core, putmsghistory
    pub fn legend_synopsis(&self) -> Option<String> {
        let pauper = self.progress.history.roleplay.pauper;
        let id = if pauper { "pauper_legacy" } else { "legacy" };
        let english = self.move_ctx.legend_synopsis.as_ref()?;
        let entry = (self.locale == Locale::Uk)
            .then(|| quest::entry("common", id, None))
            .flatten();
        Some(match entry.and_then(|e| e.synopsis) {
            Some(own) => quest::render(own, &self.quest_facts()),
            None => english.clone(),
        })
    }

    /// What C's `convert_arg` reads, for the translation's codes.
    // C: questpgr.c convert_arg
    pub(super) fn quest_facts(&self) -> Facts<'_> {
        let female = self.flags_female();
        let config = nethacked_core::get_role_quest_config_or_default(self.role_name());
        let role = role_stats(self.role_name());
        let rank = |level: u32| role.map_or("Player", |r| rank_of(r, level, female));
        let named = |r: &nethacked_data::role_tables::RoleStats| {
            r.name_female.filter(|_| female).unwrap_or(r.name)
        };
        let original = self.ualignbase_original();
        let god = self.align_gname(super::convert::alignment_of(original));
        let bare = |name: &'static str| name.strip_prefix("The ").unwrap_or(name);
        let lawful = self
            .pantheon_role()
            .is_some_and(|r| nethacked_data::align_gtitle(r, Some(Alignment::Lawful)) == "goddess");
        Facts {
            player: &self.arena.actors[self.player_id].name,
            role: role.map_or("", named),
            female,
            rank: rank(self.hero_level()),
            quest_rank: rank(QUEST_MIN_LEVEL),
            leader: bare(config.leader_name),
            nemesis: bare(config.nemesis_name),
            guardian: config.guardian_name,
            artifact: config.artifact_name,
            home: config.home_desc,
            intermed: config.goal_desc,
            god: god.into(),
            god_female: self.gtitle() == "goddess", // typed: C's strcmpi in role_init
            lawful_god: self.align_gname(Some(Alignment::Lawful)).into(),
            lawful_female: lawful,
            leader_gend: self.quest_state.ldrgend,
            nemesis_gend: self.quest_state.nemgend,
            align_base: original,
            align_now: alignment_type(self.hero_alignment()),
            blind: self.blind(),
        }
    }
}

/// C's made-up synopsis, of the translated text; a code cut in two goes.
fn made_uk(text: &str) -> String {
    let mut made = made_synopsis(text);
    if let Some(open) = made.rfind('{').filter(|&i| !made[i..].contains('}')) {
        made.truncate(open);
        made.push(']');
    }
    made
}
