//! Every entry of the extracted word tables has its Ukrainian word.

use nethacked_data::display_words::{BOGUSMONS, HALLU_GODS, HALU_TRAPNAMES, HCOLORS, HLIQUIDS};
use nethacked_i18n::body_parts::{body_part_uk, body_state_uk};
use nethacked_i18n::imagined::{
    bogon_uk, hallu_god_uk, halu_trapname_uk, hcolor_uk, hliquid_uk, BogonForm, Case, Noun,
    UkGender,
};
use nethacked_i18n::{Messages, MonHand};
use nethacked_types::Locale;

/// The first column of a table's rows.
fn keys(table: &'static str) -> Vec<&'static str> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').next().unwrap())
        .collect()
}

/// A word is there, Ukrainian, and without a stray Latin letter.
fn assert_word(en: &str, word: &str) {
    assert!(!word.is_empty(), "{en}: empty");
    assert!(
        !word.chars().any(|c| c.is_ascii_alphabetic()),
        "{en}: {word}"
    );
}

/// Each list of forms has one form or `n`.
fn assert_counts(table: &'static str, n: usize) {
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        for list in line.split('\t').skip(2) {
            let count = list.split(',').count();
            assert!(count == 1 || count == n, "{line}");
        }
    }
}

fn assert_nouns(names: &[&str], table: &'static str, find: fn(&str) -> Option<Noun>) {
    assert_eq!(keys(table), names);
    assert_counts(table, 6);
    for en in names {
        let noun = find(en).unwrap_or_else(|| panic!("no word for {en}"));
        Case::ALL.map(|case| assert_word(en, noun.form(case)));
    }
}

#[test]
fn every_color_has_its_word() {
    assert_eq!(
        keys(include_str!("../data/imagined/colors.uk.tsv")),
        HCOLORS
    );
    for en in HCOLORS {
        let word = hcolor_uk(en, UkGender::Masculine, Case::Nominative).unwrap();
        assert_word(en, &word);
    }
}

#[test]
fn every_liquid_god_and_trap_has_its_word() {
    let liquids = include_str!("../data/imagined/liquids.uk.tsv");
    assert_nouns(HLIQUIDS, liquids, hliquid_uk);
    let gods = include_str!("../data/imagined/gods.uk.tsv");
    assert_nouns(HALLU_GODS, gods, hallu_god_uk);
    let traps = include_str!("../data/imagined/traps.uk.tsv");
    assert_nouns(HALU_TRAPNAMES, traps, halu_trapname_uk);
}

#[test]
fn every_bogus_monster_has_its_word() {
    let table = include_str!("../data/imagined/bogusmons.uk.tsv");
    // the padding of makedefs, and C's `bogon_codes`
    let names: Vec<_> = BOGUSMONS
        .iter()
        .map(|line| {
            let line = line.trim_end_matches('_');
            line.strip_prefix(['-', '_', '+', '|', '=']).unwrap_or(line)
        })
        .collect();
    assert_eq!(keys(table), names);
    assert_counts(table, 5);
    use BogonForm as F;
    for en in names {
        let bogon = bogon_uk(en).unwrap_or_else(|| panic!("no word for {en}"));
        [F::Nominative, F::Genitive, F::Accusative]
            .into_iter()
            .chain([F::NominativePlural, F::GenitivePlural])
            .for_each(|form| assert_word(en, bogon.form(form)));
    }
}

/// The words of the sim's copy of `mbodypart`'s tables and special cases, and
/// of `MonHand`.
fn body_words() -> Vec<&'static str> {
    let source = include_str!("../../nethacked-sim/src/trap/parts.rs");
    let (_, tables) = source.split_once("type Parts").unwrap();
    let (tables, _) = tables.split_once("impl SimulationWorld").unwrap();
    let code = tables.lines().map(|l| l.split("//").next().unwrap());
    let mut words: Vec<&str> = code.flat_map(|l| l.split('"').skip(1).step_by(2)).collect();
    use MonHand as H;
    let hands = [
        H::Hand,
        H::Paw,
        H::Claw,
        H::Tentacle,
        H::Wing,
        H::Forehoof,
        H::Ray,
    ];
    let more = [
        H::PectoralFin,
        H::Segment,
        H::Pedipalp,
        H::ScaleGap,
        H::Grasp,
    ];
    let last = [H::Swirl, H::Strand, H::Foreclaw];
    words.extend(hands.into_iter().chain(more).chain(last).map(MonHand::en));
    words
}

#[test]
fn every_body_part_has_its_cases() {
    let words = body_words();
    assert!(words.len() > 200, "parts.rs was not read: {}", words.len());
    assert_counts(include_str!("../data/body_parts.uk.tsv"), 6);
    for en in words {
        if let Some(state) = body_state_uk(en, UkGender::Plural, Case::Instrumental) {
            assert_word(en, &state);
            continue;
        }
        let part = body_part_uk(en).unwrap_or_else(|| panic!("no word for {en}"));
        for case in Case::ALL {
            assert_word(en, part.singular(case));
            assert_word(en, part.plural(case));
        }
    }
}

#[test]
fn a_color_agrees_and_declines() {
    use Case::{Genitive, Instrumental, Nominative};
    use UkGender::{Feminine, Masculine, Neuter, Plural};
    let of = |g, c| hcolor_uk("swirly", g, c).unwrap();
    assert_eq!(of(Masculine, Instrumental), "закрученим");
    assert_eq!(of(Feminine, Genitive), "закрученої");
    assert_eq!(of(Neuter, Nominative), "закручене");
    assert_eq!(of(Plural, Instrumental), "закрученими");
    assert_eq!(hcolor_uk("ecru", Feminine, Genitive).unwrap(), "екрю");
}

/// C `rottenfood` names the state of the hero's form; Ukrainian does too.
#[test]
fn a_rotten_meal_names_the_state_of_her_form() {
    let said = |head| Messages::rather_light_headed(head, Locale::Uk);
    assert_eq!(said("light headed"), "Ви почуваєтеся трохи запамороченим.");
    assert_eq!(said("viscous"), "Ви почуваєтеся трохи в'язким.");
}
