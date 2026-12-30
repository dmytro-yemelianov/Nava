//! The Ukrainian name of an item by its English one.

use nethacked_types::Locale;

use crate::{objnam, t_monster, uk_from_table, OBJECTS_UK_TSV};

/// The names that are not read from `data/objects.uk.tsv`.
const OWN: &[(&str, &str)] = &[
    ("long sword", "довгий меч"),
    ("short sword", "короткий меч"),
    ("dagger", "кинджал"),
    ("bow", "лук"),
    ("arrow", "стріла"),
    ("crossbow", "арбалет"),
    ("crossbow bolt", "арбалетний болт"),
    ("club", "кийок"),
    ("shield", "щит"),
    ("small shield", "малий щит"),
    ("plate mail", "латний обладунок"),
    ("leather armor", "шкіряна броня"),
    ("potion of healing", "зілля зцілення"),
    ("potion of extra healing", "зілля сильного зцілення"),
    ("potion of water", "зілля води"),
    ("potion of holy water", "зілля святої води"),
    ("potion of unholy water", "зілля нечестивої води"),
    ("potion of polymorph", "зілля поліморфізму"),
    ("potion of acid", "зілля кислоти"),
    ("scroll of teleportation", "сувій телепортації"),
    ("scroll of identify", "сувій розпізнання"),
    ("scroll of remove curse", "сувій зняття прокляття"),
    ("scroll of enchant weapon", "сувій чарування зброї"),
    ("scroll of enchant armor", "сувій чарування броні"),
    ("scroll of genocide", "сувій геноциду"),
    ("wand of striking", "жезл удару"),
    ("wand of cold", "жезл холоду"),
    ("wand of fire", "жезл вогню"),
    ("wand of sleep", "жезл сну"),
    ("wand of death", "жезл смерті"),
    ("wand of digging", "жезл копання"),
    ("wand of wishing", "жезл бажань"),
    ("wand of polymorph", "жезл поліморфізму"),
    ("magic marker", "чарівний маркер"),
    ("food ration", "пайок"),
    ("booze", "хміль"),
    ("corpse", "труп"),
    ("lizard corpse", "труп ящірки"),
    ("amulet of yendor", "Амулет Єндора"),
    ("bell of opening", "Дзвін Відкриття"),
    ("candelabrum of invocation", "Свічник Поклику"),
    ("book of the dead", "Книга Мертвих"),
    ("silver saber", "срібна шабля"),
    ("mace", "булава"),
    ("chain mail", "кольчуга"),
    (
        "silver dragon scale mail",
        "обладунок зі срібної драконячої луски",
    ),
    ("cloak of magic resistance", "плащ опору магії"),
    ("wand of teleportation", "жезл телепортації"),
    (
        "wand of secret door detection",
        "жезл виявлення потайних дверей",
    ),
    ("potion of speed", "зілля швидкості"),
    ("scroll of charging", "сувій заряджання"),
    ("sack", "мішок"),
    ("bag of holding", "чарівна торба"),
    ("chest", "скриня"),
    ("magic lamp", "чарівна лампа"),
    ("oil lamp", "олійна лампа"),
    ("boulder", "валун"),
    ("apple", "яблуко"),
    ("spellbook of force bolt", "книга заклять: силовий удар"),
    ("spellbook of healing", "книга заклять: зцілення"),
    ("amulet of reflection", "амулет відбиття"),
    ("excalibur", "Екскалібур"),
    ("vorpal blade", "Гостросічний меч"),
    ("mjollnir", "Мйольнір"),
    ("magicbane", "Чарозгуба"),
    ("the eye of the aethiopica", "Око Етіопіки"),
    ("gold piece", "золоті монети"),
    ("luckstone", "камінь удачі"),
    ("wax candle", "воскова свічка"),
    ("the orb of fate", "Сфера Долі"),
    ("the heart of ahriman", "Серце Аримана"),
    ("the magic mirror of merlin", "Чарівне дзеркало Мерліна"),
    ("the eyes of the overworld", "Очі Верхнього Світу"),
    ("the master key of thievery", "Відмичка Злодійства"),
    ("the tsurugi of muramasa", "Цуруґі Мурамаси"),
    (
        "the platinum yendorian express card",
        "Платинова картка «Єндор Експрес»",
    ),
    ("the staff of aesculapius", "Посох Асклепія"),
    ("the orb of detection", "Сфера Виявлення"),
    ("sprig of wolfsbane", "гілочка аконіту"),
    (
        "cheap plastic imitation of the amulet of yendor",
        "дешева пластикова імітація Амулета Єндора",
    ),
];

/// Translates item names to the specified locale.
pub fn t_item(name: &str, locale: Locale) -> String {
    if locale == Locale::En {
        return name.to_string();
    }
    let lower = name.to_lowercase();
    if let Some((_, uk)) = OWN.iter().find(|(en, _)| *en == lower) {
        return (*uk).to_string();
    }
    if let Some(stripped) = lower.strip_suffix("corpse") {
        return objnam::corpse_of_uk(&t_monster(stripped.trim(), locale));
    }
    uk_from_table(OBJECTS_UK_TSV, name).map_or_else(|| name.to_string(), str::to_string)
}
