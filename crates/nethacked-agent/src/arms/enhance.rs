//! `#enhance`: C's menu of skills (weapon.c `enhance_weapon_skill`,
//! `add_skills_to_menu`), and the same list for the dumplog (`show_skills`).

use nethacked_core::skills::{
    can_advance, can_advance_freely, could_advance, next_level, peaked_skill,
    practice_needed_to_advance, slots_required,
};
use nethacked_data::RoleId;
use nethacked_i18n::{DebugLine, Messages};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Skill, SkillTree, MAXULEV};

use super::Arm;
use crate::command::{Answer, MenuMode, Plan, Prompt, PromptKind, Reply};
use crate::getobj::Answers;
use crate::menus::{auto_line, heading, line, MenuAsk};
use crate::session::AgentSession;

/// One line of C's skill list: a heading, a legend or a skill's row; the
/// skill is set on a row a pick advances.
pub(crate) struct SkillLine {
    pub(crate) text: String,
    pub(crate) skill: Option<Skill>,
    /// C `add_menu_heading`: a range's name, nothing else.
    pub(crate) heading: bool,
}

impl AgentSession {
    /// The menu, `PICK_ONE` when a skill can advance (its rows lettered in
    /// order, as tty letters them), else shown with nothing to pick. A pick
    /// is the engine's `Enhance`: `skill_advance`, C's "You feel you could
    /// be more dangerous!" and the tip. The debug mode's hero may do without
    /// practice, and picks until she picks none.
    // C: weapon.c enhance_weapon_skill
    pub(super) fn enhance(&self, answers: &mut Answers) -> Arm {
        let w = self.world();
        if w.wizard() && advances_freely(w, answers)? {
            return self.enhance_freely(answers);
        }
        let list = SkillList::of(w, &w.hero.skills, false);
        Ok(match list.pick(answers)? {
            Some(skill) => Plan::Act(ActionAst::Enhance(skill)),
            None => Plan::Show(Vec::new()),
        })
    }

    // C: weapon.c enhance_weapon_skill, speedy
    fn enhance_freely(&self, answers: &mut Answers) -> Arm {
        let w = self.world();
        let mut tree = w.hero.skills.clone();
        let mut picked = Vec::new();
        while let Some(skill) = SkillList::of(w, &tree, true).pick(answers)? {
            tree.available_slots -= i32::from(slots_required(&tree, skill));
            tree.skills.insert(skill, next_level(tree.level(skill)));
            tree.record.push(skill);
            picked.push(skill);
            // C: the loop ends when nothing is left to advance
            if !Skill::ALL.iter().any(|s| can_advance_freely(&tree, *s)) {
                break;
            }
        }
        Ok(Plan::Act(ActionAst::EnhanceFreely(picked)))
    }
}

/// "Advance skills without practice?"
// C: weapon.c enhance_weapon_skill
fn advances_freely(w: &SimulationWorld, answers: &mut Answers) -> Result<bool, Reply> {
    match answers.take() {
        Some(answer) => Ok(*answer == Answer::YesNo('y')),
        None => Err(Reply::Ask(Prompt {
            id: "yn_function:enhance".into(),
            text: DebugLine::AdvanceFreely.text(w.locale).into(),
            kind: PromptKind::YesNo {
                choices: "yn".into(),
            },
        })),
    }
}

/// The skills `tree` holds, as the menu shows them; `speedy` without practice.
struct SkillList<'a> {
    w: &'a SimulationWorld,
    tree: &'a SkillTree,
    speedy: bool,
}

impl<'a> SkillList<'a> {
    fn of(w: &'a SimulationWorld, tree: &'a SkillTree, speedy: bool) -> Self {
        Self { w, tree, speedy }
    }

    // C: weapon.c can_advance
    fn can_advance(&self, skill: Skill) -> bool {
        match self.speedy {
            true => can_advance_freely(self.tree, skill),
            false => can_advance(self.tree, skill),
        }
    }

    fn title(&self, to_advance: bool) -> String {
        let loc = self.w.locale;
        let mut title = Messages::enhance_menu_title(to_advance, loc).to_string();
        if self.w.wizard() && !self.speedy {
            title += &Messages::slots_available(self.tree.available_slots, loc);
        }
        title
    }

    /// The menu, and the skill picked in it.
    // C: weapon.c enhance_weapon_skill
    fn pick(&self, answers: &mut Answers) -> Result<Option<Skill>, Reply> {
        let to_advance = Skill::ALL.into_iter().any(|s| self.can_advance(s));
        let lines = self.enhance_lines();
        let title = self.title(to_advance);
        if !to_advance {
            return match answers.take() {
                Some(_) => Ok(None),
                None => Err(ask(title, page(lines))),
            };
        }
        let rows = lines.into_iter().map(|l| match l.skill {
            Some(_) => (l.skill, auto_line(l.text, None)),
            None if l.heading => (None, heading(l.text)),
            None => (None, line(l.text, "")),
        });
        let ask = MenuAsk {
            id: "enhance",
            title,
            how: MenuMode::One,
        };
        let picked = ask.select(rows.collect(), answers)?.unwrap_or_default();
        Ok(picked.first().map(|(skill, _)| *skill))
    }

    /// The menu's lines: the legend when a row is flagged "*" or "#", a blank
    /// line after it, then C `add_skills_to_menu`, selectable when any skill
    /// can, could or did peak.
    // C: weapon.c enhance_weapon_skill
    fn enhance_lines(&self) -> Vec<SkillLine> {
        let (w, tree) = (self.w, self.tree);
        let loc = w.locale;
        let shown = || Skill::ALL.into_iter().filter(|s| !tree.restricted(*s));
        let to_advance = shown().filter(|s| self.can_advance(*s)).count();
        let eventually = shown().filter(|s| !self.can_advance(*s) && could_advance(tree, *s));
        let eventually = eventually.count();
        let flagged = |s: &Skill| !self.can_advance(*s) && !could_advance(tree, *s);
        let maxxed = shown()
            .filter(|s| flagged(s) && peaked_skill(tree, *s))
            .count();
        let text = |text: String| SkillLine {
            text,
            skill: None,
            heading: false,
        };
        let mut lines = Vec::new();
        if eventually > 0 {
            let level = w.arena.actors.get(w.player_id).map_or(1, |p| p.level);
            lines.push(text(Messages::enhance_may(
                eventually,
                level < MAXULEV,
                loc,
            )));
        }
        if maxxed > 0 {
            lines.push(text(Messages::enhance_peaked(maxxed, loc)));
        }
        if eventually > 0 || maxxed > 0 {
            lines.push(text(String::new()));
        }
        lines.extend(self.skill_lines(to_advance + eventually + maxxed > 0));
        lines
    }

    /// C `add_skills_to_menu(win, selectable, speedy)`: each range's heading,
    /// then its unrestricted skills, names padded to the longest. A skill that
    /// can advance has its letter in front; when `selectable`, the others keep
    /// the letter's room, "*" for one that could and "#" for one that peaked.
    // C: weapon.c add_skills_to_menu
    fn skill_lines(&self, selectable: bool) -> Vec<SkillLine> {
        let (w, tree) = (self.w, self.tree);
        let loc = w.locale;
        // C martial_bonus()
        let martial = matches!(w.role_id, Some(RoleId::Samurai | RoleId::Monk));
        let name = |s: Skill| Messages::skill_name(s, martial, loc);
        let shown = Skill::ALL.into_iter().filter(|s| !tree.restricted(*s));
        let longest = shown.map(|s| name(s).chars().count()).max().unwrap_or(0);
        let mut lines = Vec::new();
        for (pass, range) in ranges().into_iter().enumerate() {
            lines.push(SkillLine {
                text: Messages::skill_range(pass, loc).into(),
                skill: None,
                heading: true,
            });
            for skill in range.iter().copied().filter(|s| !tree.restricted(*s)) {
                let advance = selectable && self.can_advance(skill);
                let prefix = self.prefix(skill, selectable);
                let level = Messages::skill_level_name(tree.level(skill), loc);
                let text = match w.wizard() {
                    true => {
                        let needs = practice_needed_to_advance(tree.level(skill));
                        let practice = (tree.practice(skill), needs);
                        Messages::debug_skill_row(prefix, (name(skill), longest), level, practice)
                    }
                    false => Messages::skill_row(prefix, name(skill), longest, level),
                };
                lines.push(SkillLine {
                    text,
                    skill: advance.then_some(skill),
                    heading: false,
                });
            }
        }
        lines
    }

    fn prefix(&self, skill: Skill, selectable: bool) -> &'static str {
        match () {
            _ if !selectable || self.can_advance(skill) => "",
            _ if could_advance(self.tree, skill) => "  * ",
            _ if peaked_skill(self.tree, skill) => "  # ",
            _ => "    ",
        }
    }
}

fn ask(text: String, kind: PromptKind) -> Reply {
    Reply::Ask(Prompt {
        id: "select_menu:enhance".into(),
        text,
        kind,
    })
}

fn page(lines: Vec<SkillLine>) -> PromptKind {
    PromptKind::Page {
        lines: lines.into_iter().map(|l| l.text).collect(),
    }
}

/// C `show_skills`: the skills with nothing to pick.
// C: weapon.c show_skills
pub(crate) fn skill_lines(w: &SimulationWorld) -> Vec<SkillLine> {
    SkillList::of(w, &w.hero.skills, false).skill_lines(false)
}

/// C `skill_ranges[]`: fighting, weapon, then spellcasting skills.
// C: weapon.c skill_ranges
fn ranges() -> [&'static [Skill]; 3] {
    let at = |s: Skill| Skill::ALL.iter().position(|x| *x == s).unwrap_or(0);
    let all: &'static [Skill] = &Skill::ALL;
    let span = |first, last| &all[at(first)..=at(last)];
    [
        span(Skill::FIRST_H_TO_H, Skill::LAST_H_TO_H),
        span(Skill::FIRST_WEAPON, Skill::LAST_WEAPON),
        span(Skill::FIRST_SPELL, Skill::LAST_SPELL),
    ]
}
