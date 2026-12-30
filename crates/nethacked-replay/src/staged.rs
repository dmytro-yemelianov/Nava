//! What a scenario set of the hero that no line of an older trace tells (one
//! without `@magic` and `@forms`), read from the script. A line that has a
//! field says it itself, and comes later.

use nethacked_data::ItemDef;
use nethacked_types::{ItemClass, Skill};

use super::hero_magic::level_of;
use super::hero_state::align_of;
use nethacked_sim::replay_access::spell_level;
use nethacked_sim::spell::Spell;
use nethacked_sim::world::SimulationWorld;

/// Applies the item `key` of the script.
// C: oraclestate.h orc_set_magic, orcforms.h orc_set_forms (the kit's)
pub(super) fn item(w: &mut SimulationWorld, key: &str, value: &str, n: Option<i64>) {
    let number = value.parse::<i64>().unwrap_or(0) as i32;
    match key {
        "blesscnt" => w.gods.ublesscnt = number,
        "angry" => w.gods.ugangr = number,
        "alignbase" => w.gods.ualignbase[0] = align_of(number.into()),
        "mtimedone" => w.hero.mtimedone = number,
        // the form's own maximum is drawn before the log, and no line has it
        "mh" => (w.hero.mh, w.hero.mhmax) = (number, w.hero.mhmax.max(number)),
        "ucreamed" => w.plight.ucreamed = number as u32,
        "skill" => skill(w, value, n.unwrap_or(0)),
        "forget" => w.spells.spl_book.clear(),
        "spell" => spell(w, &value.replace('_', " "), n.unwrap_or(0) as i32),
        _ => {}
    }
}

fn skill(w: &mut SimulationWorld, name: &str, level: i64) {
    let name = name.replace('_', " ");
    // typed: the script names a skill by the text of C skill_name, as the kit does
    let of_name = |s: &Skill| [s.name(false), s.name(true)].contains(&name.as_str());
    let skill = Skill::ALL.into_iter().find(of_name);
    let skill = skill.unwrap_or_else(|| panic!("{name} is not a skill of C"));
    let (level, tree) = (level_of(level), &mut w.hero.skills);
    tree.skills.insert(skill, level);
    tree.max.insert(skill, tree.max_level(skill).max(level));
}

fn spell(w: &mut SimulationWorld, name: &str, sp_know: i32) {
    let ruleset = w.ruleset.clone();
    let books = ruleset.items.iter();
    let mut books = books.filter(|i| i.class == ItemClass::Spellbook);
    let is_it = |i: &&ItemDef| i.name.strip_prefix("spellbook of ") == Some(name);
    let book = books.find(is_it);
    let taught = book.and_then(|b| Some((b.id?, spell_level(b))));
    let (sp_id, sp_lev) = taught.unwrap_or_else(|| panic!("{name} is not a spell of C"));
    w.spells.spl_book.push(Spell {
        sp_id,
        sp_lev,
        sp_know,
    });
}
