//! One test per rule of card U2, over the whole table the rule is about.

use nethacked_i18n::declension::{counted_form, decline, gender_of, known};
use nethacked_i18n::imagined::{drawn_god_uk, Case};
use nethacked_i18n::{t_monster, Locale, Messages};

const NOUNS: &str = include_str!("../data/nouns.uk.tsv");
const OBJECTS: &str = include_str!("../data/objects.uk.tsv");

fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    let rows = table.lines().filter(|l| !l.starts_with('#'));
    rows.map(|row| row.split('\t').collect())
}

fn latin(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_alphabetic())
}

fn monsters() -> impl Iterator<Item = &'static str> {
    let neutral = nethacked_data::PMNAMES.iter().flatten().flatten().copied();
    nethacked_data::BESTIARY
        .iter()
        .map(|m| m.name)
        .chain(neutral)
}

#[test]
fn no_noun_has_a_broken_form() {
    for row in rows(NOUNS).filter(|r| r.len() == 5) {
        for form in row[3].split(',').chain(row[4].split(',')) {
            for end in ["оа", "аа", "уа", "оом", "аом", "уом"] {
                assert!(!form.ends_with(end), "{}: {form}", row[0]);
            }
        }
        // a hard inanimate masculine noun has "-і" in the locative, the suffix "-к" apart
        let six: Vec<&str> = row[3].split(',').collect();
        let hard = !six[0].ends_with(['к', 'г', 'х', 'ь', 'й', 'а', 'я', 'о', 'у', 'є', 'і', 'и']);
        if row[1] == "m" && row[2] == "i" && six.len() == 6 && hard {
            assert!(!six[5].ends_with('у'), "{}: {}", row[0], six[5]);
        }
    }
}

#[test]
fn a_noun_of_no_singular_has_every_case() {
    for row in rows(NOUNS).filter(|r| r.len() == 5 && r[1] == "pl") {
        for case in [Case::Dative, Case::Instrumental, Case::Locative] {
            let six: Vec<&str> = row[3].split(',').collect();
            if six.len() == 6 {
                assert_eq!(decline(six[0], case), six[case as usize], "{}", row[0]);
            }
        }
    }
}

/// Items 1, 2, 3 and 12: a case is asked of these names, so each has its forms.
#[test]
fn every_monster_has_a_ukrainian_name_that_declines() {
    for name in monsters() {
        let uk = t_monster(name, Locale::Uk);
        assert!(!latin(&uk) && known(&uk), "{name}: {uk}");
    }
}

#[test]
fn a_housecat_is_a_soft_adjective() {
    let cat = t_monster("housecat", Locale::Uk);
    assert_eq!(decline(&cat, Case::Genitive), "домашнього кота");
}

/// Item 4.
#[test]
fn every_race_has_a_name_for_a_woman() {
    for race in ["human", "elf", "dwarf", "gnome", "orc"] {
        let (man, woman) = (
            Messages::race_of(race, false),
            Messages::race_of(race, true),
        );
        assert!(!latin(&woman) && !latin(&man), "{race}: {man}, {woman}");
        assert!(race == "human" || man != woman, "{race}: {woman}");
    }
}

/// Item 5: a place has the locative and "до" the genitive.
#[test]
fn every_branch_is_named_in_its_case() {
    for dnum in 0..9 {
        let nom = Messages::dungeon_name(dnum, Locale::Uk);
        let at = Messages::dungeon_name_in(dnum);
        let to = Messages::dungeon_name_of(nom);
        assert!(!latin(at) && !latin(to), "{dnum}: {at}, {to}");
    }
}

/// Item 6.
#[test]
fn every_god_of_a_role_is_declined() {
    use nethacked_data::RoleId as R;
    let roles = [
        R::Archaeologist,
        R::Barbarian,
        R::Caveman,
        R::Healer,
        R::Knight,
        R::Monk,
        R::Priest,
        R::Rogue,
        R::Ranger,
        R::Samurai,
        R::Tourist,
        R::Valkyrie,
        R::Wizard,
    ];
    for role in roles {
        let pantheon = nethacked_data::get_pantheon_for_role(role);
        for god in [pantheon.lawful, pantheon.neutral, pantheon.chaotic] {
            let god = god.name.trim_start_matches('_');
            for case in [Case::Genitive, Case::Dative, Case::Accusative] {
                let said = drawn_god_uk(god, case);
                assert!(!latin(&said), "{role:?} {god}: {said}");
            }
        }
    }
}

/// Item 10: a stack is named in the plural, wherever the name has one.
#[test]
fn every_object_is_counted() {
    for row in rows(OBJECTS).filter(|r| r.len() == 2) {
        let uk = row[1];
        if !known(uk) {
            continue;
        }
        let several = counted_form(2, uk);
        let grown = several != uk;
        assert!(!grown || gender_of(&several).is_some(), "{uk}: {several}");
    }
}

/// Item 14, and the names of item 15.
#[test]
fn one_word_for_a_monster_and_one_for_a_spell() {
    let tables = [
        OBJECTS,
        include_str!("../data/monsters.uk.tsv"),
        include_str!("../data/symbols.uk.tsv"),
        include_str!("../data/spells.uk.tsv"),
    ];
    for row in tables.iter().flat_map(|t| t.lines()) {
        for word in ["монстр", "заклинан", "руничн"] {
            assert!(!row.to_lowercase().contains(word), "{row}");
        }
    }
    let names: Vec<&str> = rows(OBJECTS)
        .filter(|r| r.len() == 2)
        .map(|r| r[1])
        .collect();
    assert_eq!(names.iter().filter(|n| **n == "японська стріла").count(), 1);
}

#[test]
fn the_women_of_two_roles_have_names_of_their_own() {
    use nethacked_i18n::role_choice::role_title;
    for (man, woman) in [("Priest", "Priestess"), ("Caveman", "Cavewoman")] {
        let said = role_title(woman, Locale::Uk);
        assert!(
            !latin(&said) && said != role_title(man, Locale::Uk),
            "{said}"
        );
    }
}

/// GR49-1: the names the engine gives a trap's missile and a boomerang.
#[test]
fn a_missile_with_no_thrower_is_named_in_ukrainian() {
    for name in ["arrow", "little dart", "boomerang", "an arrow"] {
        for line in [
            Messages::thitu_miss(name, false, Locale::Uk),
            Messages::thitu_miss(name, true, Locale::Uk),
            Messages::thitu_hit(name, 3, Locale::Uk),
        ] {
            assert!(!latin(&line), "{line}");
        }
    }
    let shown = Messages::thitu_hit("кинджал", 3, Locale::Uk);
    assert_eq!(shown, "У вас влучає кинджал.");
}

/// GR49-5.
#[test]
fn a_pet_she_ate_is_in_the_accusative() {
    let line = Messages::eating_was_bad_idea("housecat", Locale::Uk);
    assert!(line.contains("їсти домашнього кота було"), "{line}");
}

/// GR49-9, and the jellyfish that took Medusa's plural.
#[test]
fn gems_and_jellyfish_are_counted() {
    assert_eq!(counted_form(5, "червоний самоцвіт"), "червоних самоцвітів");
    assert_eq!(counted_form(5, "медуза"), "медуз");
    assert_eq!(decline("Медуза", Case::Accusative), "Медузу");
}

/// The older lines the review of GR49 met in play.
#[test]
fn the_end_and_the_hand_are_told_in_their_case() {
    assert_eq!(
        decline("бідолаха Hachi", Case::Accusative),
        "бідолаху Hachi"
    );
    for descr in ["iron ball", "iron chain"] {
        assert!(!latin(&Messages::wielded_uk(descr)), "{descr}");
    }
    let place = |dnum| {
        let at = Messages::dungeon_at(dnum, Locale::Uk);
        Messages::topten_where(at, None, None, Locale::Uk)
    };
    assert_eq!(place(0), " в Підземеллі Загибелі");
    assert_eq!(place(5), " у Форті Лудіос");
    assert_eq!(Messages::topten_fate("died", true, Locale::Uk), "померла");
}
