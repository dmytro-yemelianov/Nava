//! The page of an item, a monster or an artifact.

use super::level::always;
use super::page::{codes, number, plain, said, text, Asked, Part, Section};
use super::{Kind, Row};
use serde_json::Value;

type Line = Option<(String, Vec<Part>)>;

fn item_rows(ask: &Asked, it: &Row) -> Vec<Line> {
    let class = text(it, "class").expect("a class");
    let num = |key: &str| number(it, key).map(|n| n.to_string());
    let word = |group: &str, key: &str| text(it, key).map(|c| ask.word(group, c));
    let look = it.get("appearance").and_then(|a| said(a, ask.locale));
    let look = look.map(|look| format!("{look} {}", ask.f.get("lookNote")));
    let skill = match it.get("skill_is_ammo").and_then(Value::as_bool) {
        Some(true) => "ammo",
        _ => "skill",
    };
    let cost = num("cost").map(|n| ask.f.with("zorkmids", &[&n]));
    // a spellbook's delay is multiplied by its level before it is a time
    let delay = num("delay").filter(|n| class != "spbook" && n != "0");
    vec![
        ask.row("class", word("item_class", "class")),
        ask.row("glyph", text(it, "glyph").map(String::from)),
        ask.row("color", word("color", "color")),
        ask.row("look", look),
        ask.row("material", word("material", "material")),
        ask.row("cost", cost),
        ask.row("weight", num("weight")),
        ask.row("prob", num("prob")),
        ask.row("spellLevel", num("spell_level")),
        ask.row("studyTurns", num("study_turns")),
        ask.row("delay", delay),
        ask.row("nutrition", num("nutrition").filter(|_| class == "food")),
        ask.row(skill, word("skill", "skill")),
        ask.row("direction", Some(ask.all("direction", &codes(it, "dir")))),
        ask.row("slot", word("armor_slot", "armor_slot")),
        ask.row("property", word("property", "property")),
        ask.row("flags", Some(ask.all("object_flag", &codes(it, "flags")))),
    ]
}

/// The object's die and what C's `dmgval` adds to it: "d6+2d6", "d4+d4", "d6+1".
fn damage(it: &Row, size: &str) -> Option<String> {
    let sides = number(it, &format!("damage_{size}")).filter(|&d| d != 0);
    let extra = it.get(&format!("damage_{size}_extra"));
    let added = extra.map(|extra| match extra["plus"].as_i64() {
        Some(plus) => plus.to_string(),
        None => {
            let many = extra["n"].as_i64().filter(|&n| n > 1);
            let many = many.map(|n| n.to_string()).unwrap_or_default();
            format!("{many}d{}", extra["d"])
        }
    });
    let dice: Vec<String> = [sides.map(|d| format!("d{d}")), added]
        .into_iter()
        .flatten()
        .collect();
    (!dice.is_empty()).then(|| dice.join("+"))
}

fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(", ")
}

fn item_combat(ask: &Asked, it: &Row) -> Vec<Line> {
    let num = |key: &str| number(it, key).map(|n| n.to_string());
    let against = |size, key| damage(it, size).map(|dice| ask.f.with(key, &[&dice]));
    let dice = joined([against("small", "vsSmall"), against("large", "vsLarge")]);
    vec![
        ask.row("damage", Some(dice)),
        ask.row("toHit", num("to_hit")),
        ask.row("ac", num("ac_bonus")),
        ask.row("mc", num("magic_cancellation")),
    ]
}

pub(super) fn item(ask: &Asked, id: &str) -> Vec<Option<Section>> {
    let it = ask.book.items.get(id).expect("an item");
    let of_it = |a: &&Row| text(a, "base") == Some(id);
    let made = ask.book.artifacts.rows.iter().filter(of_it);
    let artifact = |a: &Row| vec![ask.link(Kind::Artifact, text(a, "id").expect("an id"))];
    let artifacts = Section {
        title: ask.words.part("kinds").get("artifact").to_string(),
        list: made.map(artifact).collect(),
        ..Default::default()
    };
    vec![
        ask.note("items", id),
        ask.rows("numbers", item_rows(ask, it)),
        ask.rows("combat", item_combat(ask, it)),
        artifacts.filled(),
        always(ask, Kind::Item, id),
    ]
}

fn attack(ask: &Asked, attack: &Value) -> Vec<Part> {
    let code = |key: &str| attack[key].as_str().expect("a code");
    let (n, d) = (attack["n"].as_i64(), attack["d"].as_i64().unwrap_or(0));
    let dice = match n {
        _ if d == 0 => None,
        Some(n) if n != 0 => Some(format!("{n}d{d}")),
        _ => Some(ask.f.with("byLevel", &[&d.to_string()])),
    };
    let words = [
        ask.word("attack_type", code("at")),
        ask.word("damage_type", code("ad")),
    ];
    let words = words.map(|w| Some(w).filter(|w| !w.is_empty()));
    vec![plain(joined(words.into_iter().chain([dice])))]
}

fn alignment(ask: &Asked, n: i64) -> String {
    match n {
        // C's A_NONE
        -128 => ask.f.get("unaligned").to_string(),
        n if n > 0 => ask.f.with("alignNote", &[&format!("+{n}")]),
        n => ask.f.with("alignNote", &[&n.to_string()]),
    }
}

fn monster_rows(ask: &Asked, m: &Row) -> Vec<Line> {
    let num = |label: &str, key: &str| ask.row(label, number(m, key).map(|n| n.to_string()));
    let word = |label: &str, group: &str, key: &str| {
        ask.row(label, text(m, key).map(|c| ask.word(group, c)))
    };
    let named =
        |label: &str, key: &str| ask.row(label, m.get(key).and_then(|n| said(n, ask.locale)));
    let aligned = number(m, "alignment").map(|n| alignment(ask, n));
    vec![
        word("class", "monster_class", "class"),
        ask.row("glyph", text(m, "glyph").map(String::from)),
        word("color", "color", "color"),
        named("male", "name_male"),
        named("female", "name_female"),
        num("level", "level"),
        num("difficulty", "difficulty"),
        num("speed", "speed"),
        num("acMon", "ac"),
        num("mr", "mr"),
        ask.row("alignment", aligned),
        num("frequency", "frequency"),
        word("size", "size", "size"),
        num("weight", "weight"),
        num("nutrition", "nutrition"),
        word("sound", "sound", "sound"),
    ]
}

/// `G_NOCORPSE` species whose glob is eaten instead.
// C: eat.c cpostfx
const GLOBS: [&str; 4] = ["GRAY_OOZE", "BROWN_PUDDING", "GREEN_SLIME", "BLACK_PUDDING"];

/// C's `mconveys` stays in the data; the row is for what can be eaten.
fn corpse_gives(ask: &Asked, m: &Row) -> Option<String> {
    let id = text(m, "id").expect("an id");
    if codes(m, "gen").contains(&"nocorpse") && !GLOBS.contains(&id) {
        return None;
    }
    let resists = ask.all("resistance", &codes(m, "conveys"));
    let gives = ask.all("property", &codes(m, "corpse_gives"));
    let some = |s: String| Some(s).filter(|s| !s.is_empty());
    Some(joined([some(resists), some(gives)]))
}

pub(super) fn monster(ask: &Asked, id: &str) -> Vec<Option<Section>> {
    let m = ask.book.monsters.get(id).expect("a monster");
    let flags: Vec<&str> = ["flags1", "flags2", "flags3"]
        .iter()
        .flat_map(|key| codes(m, key))
        .collect();
    let attacks = m.get("attacks").and_then(Value::as_array);
    let attacks = Section {
        list: attacks
            .into_iter()
            .flatten()
            .map(|a| attack(ask, a))
            .collect(),
        ..ask.section("attacks")
    };
    let resists = ask.all("resistance", &codes(m, "resists"));
    let made = ask.all("generation_flag", &codes(m, "gen"));
    let traits = [
        ask.row("resists", Some(resists)),
        ask.row("conveys", corpse_gives(ask, m)),
        ask.row("gen", Some(made)),
        ask.row("flags", Some(ask.all("monster_flag", &flags))),
    ];
    vec![
        ask.rows("numbers", monster_rows(ask, m)),
        attacks.filled(),
        ask.rows("traits", traits),
        always(ask, Kind::Monster, id),
    ]
}

/// What an artifact's `{adtyp, damn, damd}` holds; `None` for C's empty one.
fn power<'a>(a: &'a Row, key: &str) -> Option<(&'a str, i64, i64)> {
    let of = a.get(key)?;
    let (n, d) = (of["n"].as_i64().unwrap_or(0), of["d"].as_i64().unwrap_or(0));
    let ad = of["ad"].as_str()?;
    (ad != "phys" || n != 0 || d != 0).then_some((ad, n, d))
}

/// C's `spec_abon` rolls `damn` to hit; `spec_dbon` rolls `damd` for damage, or adds the
/// damage again where `damd` is 0.
fn artifact_attack(ask: &Asked, a: &Row) -> Option<String> {
    let (ad, n, d) = power(a, "attack")?;
    let to_hit = (n != 0).then(|| ask.f.with("toHitDie", &[&n.to_string()]));
    let harm = match d {
        0 => ask.f.get("dmgAgain").to_string(),
        d => ask.f.with("dmgDie", &[&d.to_string()]),
    };
    let kind = Some(ask.word("damage_type", ad)).filter(|w| !w.is_empty());
    Some(joined([kind, to_hit, Some(harm)]))
}

fn artifact_rows(ask: &Asked, a: &Row) -> Vec<Line> {
    let num = |key: &str| number(a, key).map(|n| n.to_string());
    let word = |group: &str, key: &str| text(a, key).map(|c| ask.word(group, c));
    let base = ask.link(Kind::Item, text(a, "base").expect("a base"));
    vec![
        Some((ask.f.get("base").to_string(), vec![base])),
        ask.row("color", word("color", "color")),
        ask.row("alignment", word("alignment", "alignment")),
        ask.row("role", word("role", "role")),
        ask.row("race", word("race", "race")),
        ask.row("cost", num("cost").map(|n| ask.f.with("zorkmids", &[&n]))),
        ask.row("gift", num("gift_value")),
        ask.row("enchant", num("gen_spe")),
    ]
}

pub(super) fn artifact(ask: &Asked, id: &str) -> Vec<Option<Section>> {
    let a = ask.book.artifacts.get(id).expect("an artifact");
    let target = |t: &Value| {
        let code = |key: &str| t[key].as_str().expect("a code");
        Some(ask.word(code("group"), code("code")))
    };
    let targets = a.get("targets").and_then(Value::as_array);
    let targets = joined(targets.into_iter().flatten().map(target));
    let against = |ad: &str| ask.word("damage_type", ad);
    let carried = a.get("carried").and_then(|c| c["ad"].as_str());
    let powers = |key: &str| Some(ask.all("artifact_power", &codes(a, key)));
    let invoke = text(a, "invoke").map(|c| ask.word("invoke", c));
    let combat = [
        ask.row("attack", artifact_attack(ask, a)),
        ask.row("targets", Some(targets)),
        ask.row("defense", power(a, "defense").map(|(ad, ..)| against(ad))),
        ask.row("carried", carried.map(against)),
    ];
    let traits = [
        ask.row("powers", powers("spfx")),
        ask.row("cpowers", powers("cspfx")),
        ask.row("invoke", invoke),
    ];
    vec![
        ask.note("artifacts", id),
        ask.rows("numbers", artifact_rows(ask, a)),
        ask.rows("combat", combat),
        ask.rows("traits", traits),
        always(ask, Kind::Artifact, id),
    ]
}
