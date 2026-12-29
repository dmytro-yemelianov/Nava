//! The quest's texts in both languages: what is translated, the names the
//! codes put in, and the legend and arrival messages.

use std::collections::BTreeMap;
use std::mem::discriminant;

use nethacked_data::level_files::LEVEL_FILES;
use nethacked_data::role_tables::{rank_of, role_stats};
use nethacked_data::{CharacterConfig, Gender, RoleId, ROLES}; // static-ok: a test over every role
use nethacked_i18n::imagined::{drawn_god_uk, Case};
use nethacked_i18n::quest::{self, Facts};
use nethacked_i18n::{t_item, t_monster, Messages};

use super::*;
use nethacked_types::Locale;

/// Every text of `quest.lua` but C's list of codes: section, id, line of an
/// array, and whether it has a synopsis.
fn english_texts() -> Vec<(String, String, Option<usize>, bool)> {
    let mut w = SimulationWorld::new_with_seed(1);
    let mut lua = w.nhl_init().unwrap();
    w.nhl_loadlua(&mut lua, QTEXT_FILE).unwrap();
    let chunk = br#"
        local out = {}
        for section, texts in pairs(questtext) do
          for id, t in pairs(texts) do
            if section ~= "msg_fallbacks" and id ~= "TEST_PATTERN" then
              if t.text then
                out[#out + 1] = section .. " " .. id .. " 0 " .. (t.synopsis and 1 or 0)
              else
                for n = 1, #t do
                  out[#out + 1] = section .. " " .. id .. " " .. n .. " 0"
                end
              end
            end
          end
        end
        listed = table.concat(out, "\n")"#;
    lua.exec(&mut w, QTEXT_FILE, chunk).unwrap();
    let listed = lua.global("listed");
    let listed = lua.check_str(Some(&listed), -1).unwrap();
    let row = |line: &str| {
        let f: Vec<&str> = line.split(' ').collect();
        let number = f[2].parse().ok().filter(|&n| n > 0);
        (f[0].into(), f[1].into(), number, f[3] == "1")
    };
    String::from_utf8(listed)
        .unwrap()
        .lines()
        .map(row)
        .collect()
}

fn hero(role: RoleId, female: bool) -> SimulationWorld {
    let gender = if female { Gender::Female } else { Gender::Male };
    let config = CharacterConfig {
        role,
        gender,
        ..CharacterConfig::default()
    };
    SimulationWorld::new_with_character(7, config)
}

// C: questpgr.c com_pager_core
#[test]
fn a_translated_section_is_whole_and_the_rest_is_counted() {
    let english = english_texts();
    let mut missing: BTreeMap<&str, usize> = BTreeMap::new();
    for (section, id, number, synopsis) in &english {
        let uk = quest::entry(section, id, *number);
        let gaps = usize::from(uk.is_none())
            + usize::from(*synopsis && uk.and_then(|e| e.synopsis).is_none());
        *missing.entry(section).or_default() += gaps;
    }
    for (section, count) in &missing {
        println!("missing in {section}: {count}");
        if !quest::entries(section).is_empty() {
            assert_eq!(*count, 0, "{section} is translated in part");
        }
    }
    assert_eq!(missing.len(), quest::SECTIONS.len());
    assert_eq!(missing["common"], 0);
    for (section, _) in quest::SECTIONS {
        for e in quest::entries(section) {
            let known = english
                .iter()
                .any(|t| t.0 == section && t.1 == e.id && t.2 == e.number);
            assert!(known, "{section} {} {:?} is no text of C", e.id, e.number);
        }
    }
}

// C: questpgr.c com_pager_core
#[test]
fn a_text_is_put_the_same_way_in_both_languages() {
    let mut seen = Vec::new();
    for (section, id, _, _) in english_texts() {
        if seen.contains(&(section.clone(), id.clone())) {
            continue;
        }
        let kinds = |locale| {
            let mut w = SimulationWorld::new_with_seed(3);
            w.set_locale(locale);
            let mut events = Vec::new();
            w.com_pager_core(&section, &id, None, &mut events);
            let kinds: Vec<_> = events.iter().map(discriminant).collect();
            (kinds, w.rn2(1_000_000))
        };
        assert_eq!(kinds(Locale::En), kinds(Locale::Uk), "{section} {id}");
        seen.push((section, id));
    }
}

/// The facts of `w` with every gender a choice can hang on turned both ways.
fn turned(w: &SimulationWorld) -> Vec<Facts<'_>> {
    (0..16u8)
        .map(|bits| {
            let mut f = w.quest_facts();
            f.nemesis_gend = bits & 1;
            f.god_female = bits & 2 != 0;
            f.lawful_female = bits & 4 != 0;
            f.blind = bits & 8 != 0;
            f
        })
        .collect()
}

/// A line that is all Ukrainian but for the hero's name.
fn all_uk(line: &str, facts: &Facts) {
    let line = line.replace(facts.player, "");
    let latin = line
        .chars()
        .any(|c| c.is_ascii_alphabetic() || "{}%".contains(c));
    assert!(!latin, "{line}");
}

// C: questpgr.c convert_line
#[test]
fn every_translated_line_renders_for_every_hero() {
    for role in ROLES.iter() {
        // static-ok: a test walks every role of C
        // static-ok: a test over every role
        for female in [false, true] {
            let w = hero(role.id, female);
            let code = w.filecode();
            for section in ["common", code.as_str()] {
                for e in quest::entries(section) {
                    for facts in turned(&w) {
                        let lines = e.text.lines().chain(e.synopsis);
                        lines.for_each(|l| all_uk(&quest::render(l, &facts), &facts));
                    }
                }
            }
        }
    }
}

const CODES: [&str; 20] = [
    "c", "r", "R", "s", "S", "l", "n", "g", "G", "H", "i", "o", "O", "Z", "d", "D", "a", "A", "C",
    "L",
];

// C: questpgr.c convert_arg
#[test]
fn every_code_has_every_case_for_every_hero() {
    for role in ROLES.iter() {
        // static-ok: a test walks every role of C
        // static-ok: a test over every role
        for female in [false, true] {
            let w = hero(role.id, female);
            let stats = role_stats(w.role_name()).unwrap();
            let ranks = (1..=30).map(|xl| rank_of(stats, xl, female));
            for facts in turned(&w) {
                for code in CODES.iter().chain(&["N", "x"]) {
                    for flag in ["nom", "gen", "dat", "acc", "ins", "loc", "voc"] {
                        all_uk(
                            &quest::render(&format!("{{{code},{flag}}}"), &facts),
                            &facts,
                        );
                    }
                }
                let plurals = "{r,pl}{R,pl}{g,pl}{c,pl}{s,pl}{C,pl}{a,f}{a,n}{x,inf}{H,at}{i,at}";
                all_uk(&quest::render(plurals, &facts), &facts);
            }
            for rank in ranks.clone() {
                let mut facts = w.quest_facts();
                facts.rank = rank;
                for flag in ["nom", "gen", "dat", "acc", "ins", "loc", "voc"] {
                    all_uk(
                        &quest::render(&format!("{{r,{flag}}}{{r,pl,{flag}}}"), &facts),
                        &facts,
                    );
                }
            }
        }
    }
}

// C: questpgr.c convert_arg
#[test]
fn a_name_of_the_tables_is_the_one_the_game_shows() {
    let uk = |line: &str, facts: &Facts| quest::render(line, facts);
    let same = |a: String, b: String| assert_eq!(a.to_lowercase(), b.to_lowercase());
    for role in ROLES.iter() {
        // static-ok: a test walks every role of C
        // static-ok: a test over every role
        let w = hero(role.id, false);
        let mut f = w.quest_facts();
        f.nemesis_gend = 0; // the game's own names are not gendered
        same(uk("{l}", &f), t_monster(f.leader, Locale::Uk));
        same(uk("{n}", &f), t_monster(f.nemesis, Locale::Uk));
        same(uk("{g}", &f), t_monster(f.guardian, Locale::Uk));
        same(uk("{o}", &f), t_item(f.artifact, Locale::Uk));
        if !w.flags_female() {
            let title = nethacked_i18n::role_choice::role_title(w.role_name(), Locale::Uk);
            same(uk("{c}", &f), title);
        }
        for god in [&f.god, &f.lawful_god] {
            let mut facts = w.quest_facts();
            facts.god = god.clone();
            same(uk("{d}", &facts), drawn_god_uk(god, Case::Nominative));
            same(uk("{d,gen}", &facts), drawn_god_uk(god, Case::Genitive));
        }
        same(uk("{Z}", &f), Messages::dungeon_name(0, Locale::Uk).into());
    }
}

// C: allmain.c newgame
#[test]
fn the_legend_is_in_the_language_of_the_session() {
    for pauper in [false, true] {
        let mut w = SimulationWorld::new_with_seed(5);
        w.progress.history.roleplay.pauper = pauper;
        w.tell_legend();
        let english = w.legend_lines();
        assert!(english[0].starts_with("It is written in the Book of"));
        w.set_locale(Locale::Uk);
        let shown = w.legend_lines();
        assert!(shown[0].starts_with("Ось що написано в Книзі"), "{shown:?}");
        let told = shown.join(" ");
        assert_eq!(told.contains("не встигли як слід"), pauper, "{told}");
        let welcome = w.welcome(true);
        assert!(matches!(&welcome[0], GameEvent::Page { lines, .. } if *lines == shown));
        w.set_locale(Locale::En);
        assert_eq!(w.legend_lines(), english);
    }
}

// C: questpgr.c com_pager_core, qt_pager
#[test]
fn a_translation_is_looked_up_where_the_text_was_found() {
    let mut w = SimulationWorld::new_with_seed(1);
    assert_eq!(w.filecode(), "Val");
    let alt = w.pager_text("Val", "goal_alt", None).unwrap();
    assert_eq!(alt.found, ("Val".into(), "goal_next".into(), None));
    w.set_locale(Locale::Uk);
    let mut events = Vec::new();
    w.qt_pager("quest_portal", &mut events);
    let told = format!("{events:?}");
    assert!(told.contains("телепатичне послання від Норни"), "{told}");
}

// C: sp_lev.c lspo_message, questpgr.c deliver_splev_message
#[test]
fn every_arrival_message_has_a_translation() {
    let files = LEVEL_FILES.iter();
    let messages: Vec<&str> = files
        .flat_map(|(_, source)| source.lines())
        .filter_map(|l| l.trim().strip_prefix("des.message(\"")?.strip_suffix("\")"))
        .collect();
    assert_eq!(messages.len(), 9);
    let mut w = SimulationWorld::new_with_seed(1);
    w.set_locale(Locale::Uk);
    for message in messages {
        w.lev_message = Some(message.into());
        let mut events = Vec::new();
        w.deliver_splev_message(&mut events);
        let GameEvent::LogMessage { text } = &events[0] else {
            panic!("{events:?}");
        };
        all_uk(text, &w.quest_facts());
    }
}
