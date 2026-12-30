use nethacked_data::ObjIdx;
use nethacked_types::{Buc, Locale};

use crate::wish::Wished;
use crate::world::SimulationWorld;

fn world(locale: Locale) -> SimulationWorld {
    let mut w = SimulationWorld::new_with_seed(1);
    w.set_locale(locale);
    w
}

/// The type and count `text` wishes for, in debug mode.
fn wished(w: &mut SimulationWorld, text: &str) -> Option<(ObjIdx, u32)> {
    match w.readobjnam(Some(text), true) {
        Wished::Object(id) => Some((
            w.obj_index_of_item(&w.arena.items[id])?,
            w.arena.items[id].quantity,
        )),
        _ => None,
    }
}

/// The name the game prints for `n` blessed, identified objects of `idx`, in
/// both languages.
fn printed(w: &mut SimulationWorld, idx: ObjIdx, n: u32) -> Option<(String, String)> {
    let kind = idx.kind()?;
    let id = w.mksobj(kind, false, false);
    w.arena.items[id].buc = Buc::Blessed;
    w.arena.items[id].quantity = n;
    w.fully_identify_obj(id);
    w.set_locale(Locale::En);
    let en = w.doname(id);
    w.set_locale(Locale::Uk);
    Some((en, w.doname(id)))
}

#[test]
fn every_printed_name_reads_back() {
    let mut w = world(Locale::Uk);
    let mut lost = Vec::new();
    let mut read = 0;
    let (mut c_loses, mut names) = (
        Vec::new(),
        std::collections::HashMap::<String, usize>::new(),
    );
    for at in 0..ObjIdx::COUNT {
        let idx = ObjIdx(at as u16);
        for n in [1, 5] {
            let Some((en, uk)) = printed(&mut w, idx, n) else {
                continue;
            };
            if n == 1 {
                if let Some(other) = names.insert(uk.clone(), at) {
                    println!("one name for {other} and {at}: {uk:?}");
                }
            }
            let same = |got| got == Some((idx, n)) || (n > 1 && got == Some((idx, 1)));
            let english = w.wish_in_english(&uk).into_owned();
            let got = wished(&mut w, &english);
            if same(got) {
                read += 1;
            } else if same(wished(&mut w, &en)) {
                lost.push(format!(
                    "{at} x{n}: {uk:?} -> {english:?} (C: {en:?}) {got:?}"
                ));
            } else {
                // what C's own English name does not read back is C's to lose
                c_loses.push(uk);
            }
        }
    }
    println!("not read in either language: {c_loses:?}");
    println!("read {read}, lost {}:\n{}", lost.len(), lost.join("\n"));
    assert!(lost.is_empty(), "{} names lost", lost.len());
}

#[test]
fn wishes_as_a_player_writes_them() {
    let w = world(Locale::Uk);
    for (typed, english) in [
        (
            "2 благословенні сувої зачарування зброї",
            "2 blessed scroll of enchant weapon",
        ),
        ("+2 сіра драконяча луска", "+2 gray dragon scales"),
        ("5 сувоїв геноциду", "5 scroll of genocide"),
        ("проклятий труп орка", "cursed corpse of orc"),
        ("статуя (лишайник)", "statue of lichen"),
        ("статуетка архонта", "figurine of Archon"),
        ("яйце (кокатрис)", "cockatrice egg"),
        ("консерва зі шпинатом", "tin of spinach"),
        ("консерва (орк; домашнє)", "tin of homemade orc"),
        (
            "дуже іржавий захищений від корозії довгий меч +1",
            "very rusty corrodeproof +1 long sword",
        ),
        ("змащений отруєний дротик", "greased poisoned dart"),
        ("зілля під назвою «foo»", "potion called foo"),
        ("статуя медузи", "statue of jellyfish"),
        ("статуя Медузи", "statue of Medusa"),
        (
            "довгий меч на ім'я Голка +3 (проклятий)",
            "cursed +3 long sword named Голка",
        ),
        ("короткий меч на ім'я Жало", "short sword named Sting"),
        ("зілля під назвою Супчик", "potion called Супчик"),
        ("жезл вогню (0:5)", "wand of fire (0:5)"),
        ("Екскалібур", "Excalibur"),
        ("2 зілля святої води", "2 potion of holy water"),
        ("сувій з написом ZELGO MER", "scroll labeled ZELGO MER"),
        ("100 золотих монет", "100 gold piece"),
    ] {
        assert_eq!(w.wish_in_english(typed), english, "{typed}");
    }
}

#[test]
fn an_english_game_and_english_text_are_as_typed() {
    let uk = world(Locale::Uk);
    let en = world(Locale::En);
    assert_eq!(uk.wish_in_english("2 blessed daggers"), "2 blessed daggers");
    assert_eq!(uk.wish_in_english("абракадабра"), "абракадабра");
    assert_eq!(en.wish_in_english("кинджал"), "кинджал");
    assert_eq!(en.species_in_english("лишайник"), "лишайник");
    assert_eq!(uk.species_in_english("лишайник"), "lichen");
    assert_eq!(uk.class_in_english("мураха"), "ant or other insect");
    assert_eq!(uk.form_in_english("червоного дракона"), "red dragon");
}

#[test]
fn every_class_description_reads_as_its_class() {
    let w = world(Locale::Uk);
    for class in nethacked_data::symbols::MONSTER_CLASS_SYMS {
        let uk = nethacked_i18n::t_explain(class.explain, Locale::Uk);
        let english = w.class_in_english(&uk).into_owned();
        let got = crate::polyself::class::name_to_monclass(&english).0;
        // C reads "mimic" as 'm' for ']' too
        let expected = if class.symbol == ']' {
            'm'
        } else {
            class.symbol
        };
        assert_eq!(got, Some(expected), "{uk} -> {english}");
    }
}

/// The scroll of genocide takes the Ukrainian name, as the English one.
#[test]
fn genocide_takes_the_name_the_game_shows() {
    let mut w = world(Locale::Uk);
    let mut events = Vec::new();
    w.do_genocide((1, 0), Some("Мураха-солдат"), None, &mut events);
    let soldier = w
        .species_index(nethacked_data::MonsterSpeciesId::SOLDIER_ANT)
        .unwrap();
    assert!(w.is_genod(soldier), "{events:?}");
}
