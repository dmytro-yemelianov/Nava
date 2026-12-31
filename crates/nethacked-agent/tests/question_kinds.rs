//! Every kind of pending question: the kind a client is told is what the engine reads (GR46-2).
//! The kinds are named by serde, so that a new one fails here until it is listed.

use nethacked_agent::{AgentSession, Command, PromptKind, Reply};
use nethacked_arena::ItemId;
use nethacked_sim::question::{ItemsAsk, MagicAsk, PendingQuestion, Then};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

/// What the engine reads where the question is one of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Reads {
    /// No line: a yes or no, a menu, a square; or the kind is in the list of its own enum.
    Other,
    /// C `getlin`, or the one key of a prompt that shows its keys.
    Line,
    /// C `getdir`.
    Direction,
    /// C `getobj`.
    Object,
    /// C `yn_function` with keys of its own.
    Keys,
}

use Reads::{Direction, Keys, Line, Object, Other};

#[rustfmt::skip]
const PENDING: &[(&str, Reads)] = &[
    ("Lift", Other), ("Identify", Other), ("Wish", Line), ("Call", Line), ("Climb", Other),
    ("Ask", Other), ("Attack", Other), ("Monster", Line), ("PayDamage", Other), ("Pay", Other),
    ("Sell", Other), ("Priest", Line), ("Position", Other), ("Direction", Direction),
    ("Trap", Other), ("Teleport", Line), ("Feature", Other), ("Lock", Other),
    ("Untrap", Object), ("Annotate", Line), ("Music", Line), ("Candle", Other), ("Loot", Other),
    ("Charge", Object), ("Tip", Other), ("Magic", Other), ("Items", Other), ("Pages", Other),
];

#[rustfmt::skip]
const MAGIC: &[(&str, Reads)] = &[
    ("CastDirection", Direction), ("CastWhere", Other), ("JumpWhere", Other), ("Browse", Other),
    ("CloudWhere", Other), ("MirrorDirection", Direction), ("RefreshSpell", Other),
    ("DifficultBook", Other), ("SpellList", Other), ("SwapSpell", Other), ("SortSpells", Other),
    ("Offer", Other), ("BecomeKind", Line), ("Become", Other), ("WereChange", Other),
    ("RemainBeast", Other), ("WriteWhat", Object), ("AddToEngraving", Other),
    ("EngraveWhat", Line), ("EarlierWishes", Other), ("CreateKind", Line), ("ForceKind", Other),
];

#[rustfmt::skip]
const ITEMS: &[(&str, Reads)] = &[
    ("InvokePortal", Other), ("InvokeDirection", Direction), ("InvokeUntrap", Direction),
    ("InvokeCharge", Object), ("GenocideSpecies", Line), ("GenocideClass", Line),
    ("ContinueEating", Other), ("MealWarning", Other), ("TinEat", Other), ("Floor", Other),
    ("FloorPick", Object), ("OfferPick", Object), ("DestroyArmor", Object),
    ("ExplodeWhere", Other), ("CrystalBall", Line), ("Terrain", Other), ("GreaseWhat", Object),
    ("StoneWhat", Object), ("JellyWhat", Object), ("TrapContinue", Other),
    ("WieldOpener", Other), ("HideOrWeb", Keys), ("GazeAt", Other), ("RemoveSaddle", Other),
    ("PoleWhere", Other), ("GrappleWhere", Other), ("GrappleMenu", Other),
];

/// What a question asked with a line goes on with; `ItemActions` also shows a menu.
#[rustfmt::skip]
const THEN: &[(&str, Reads)] = &[
    ("BreakWand", Other), ("CannedObject", Other), ("Options", Other), ("OptionValue", Line),
    ("DropClasses", Other), ("PayItemized", Other), ("PayThing", Other), ("LevelPort", Other),
    ("DropAuto", Other), ("DropThings", Other), ("DropCorpse", Other), ("ItemActions", Line),
    ("AdjustSlot", Line), ("UsedLetter", Other), ("LookMenu", Other), ("LookItem", Other),
    ("LookWord", Line), ("MoreInfo", Other), ("HelpMenu", Other), ("ExtList", Line),
    ("WhatDoes", Line), ("ThereWay", Direction), ("SquareMenu", Other), ("NameMonster", Line),
    ("SpellToCast", Other), ("Reroll", Other), ("Tutorial", Other), ("GlovesOff", Other),
    ("Explore", Other), ("EnterGehennom", Other), ("Die", Other), ("Debug", Line),
    ("TravelGoal", Other), ("Repeated", Line),
];

/// The names serde knows the variants of `T` by, read from its refusal of another.
fn variants<T: DeserializeOwned>() -> Vec<String> {
    let refused = serde_json::from_value::<T>(json!("__none__")).err();
    let why = refused.expect("no such variant").to_string();
    let listed = why.split_once("expected").expect("the names").1;
    listed
        .split('`')
        .skip(1)
        .step_by(2)
        .map(String::from)
        .collect()
}

fn listed(table: &[(&str, Reads)]) -> Vec<String> {
    table.iter().map(|(name, _)| name.to_string()).collect()
}

#[test]
fn every_kind_of_question_is_listed() {
    assert_eq!(variants::<PendingQuestion>(), listed(PENDING));
    assert_eq!(variants::<MagicAsk>(), listed(MAGIC));
    assert_eq!(variants::<ItemsAsk>(), listed(ITEMS));
    assert_eq!(variants::<Then>(), listed(THEN));
}

/// A value of each kind that the engine reads as more than a line.
fn samples() -> Vec<(Reads, Value)> {
    let item = serde_json::to_value(ItemId::default()).unwrap();
    let at = json!({"x": 5, "y": 5});
    let casting = json!({"book": item, "force": false});
    let magic =
        |ask: Value| json!({"Magic": {"ask": ask, "prompt": "?", "rows": [], "then_call": null}});
    let items = |ask: Value| json!({"Items": {"ask": ask, "prompt": "?", "rows": []}});
    let mut all = vec![
        (
            Direction,
            json!({"Direction": {"prompt": "?", "obj": null}}),
        ),
        (
            Direction,
            magic(json!({"CastDirection": {"casting": casting}})),
        ),
        (
            Direction,
            magic(json!({"MirrorDirection": {"mirror": item}})),
        ),
        (Direction, items(json!({"InvokeDirection": {"obj": item}}))),
        (Direction, items(json!({"InvokeUntrap": {"obj": item}}))),
        (
            Direction,
            json!({"Ask": {"prompt": "?", "form": "Line", "then": "ThereWay", "rows": [], "spent": 0}}),
        ),
        (Keys, items(json!("HideOrWeb"))),
        (
            Object,
            json!({"Charge": {"prompt": "?", "scroll": "Uncursed", "spent": 0}}),
        ),
        (
            Object,
            json!({"Untrap": {"prompt": "?", "stage": {"Tool": {"at": at}},
            "force": false, "invoked": null, "spent": 0}}),
        ),
        (
            Object,
            magic(json!({"WriteWhat": {"pen": item, "paper": item}})),
        ),
        (Object, items(json!("OfferPick"))),
        (Object, items(json!({"FloorPick": {"kit": null}}))),
    ];
    let of_item = [
        ("InvokeCharge", "obj"),
        ("DestroyArmor", "scroll"),
        ("GreaseWhat", "can"),
        ("StoneWhat", "stone"),
    ];
    for (name, field) in of_item {
        all.push((Object, items(json!({name: {field: item}}))));
    }
    let jelly = json!({"JellyWhat": {"jelly": item, "split_from": null}});
    all.push((Object, items(jelly)));
    all
}

fn told(pending: &Value) -> Reads {
    let mut s = AgentSession::new(1).unwrap();
    s.set_dev(true);
    // something to sacrifice and something to eat, else a letter is not asked for
    s.stage(r#"{"items":[{"name":"Amulet of Yendor"},{"name":"food ration"}]}"#)
        .unwrap();
    let question: PendingQuestion =
        serde_json::from_value(pending.clone()).unwrap_or_else(|why| panic!("{pending}: {why}"));
    s.world_mut().pending = Some(question);
    let Reply::Ask(prompt) = s.command(Command::Answer, &[]) else {
        panic!("{pending}: no question");
    };
    match prompt.kind {
        PromptKind::Direction => Direction,
        PromptKind::Item { .. } => Object,
        PromptKind::YesNo { .. } => Keys,
        PromptKind::Text => Line,
        _ => Other,
    }
}

#[test]
fn a_client_is_told_what_the_engine_reads() {
    for (reads, pending) in samples() {
        assert_eq!(told(&pending), reads, "{pending}");
    }
}

/// A kind the lists give a direction, a letter or keys has a sample above.
#[test]
fn every_such_kind_has_a_sample() {
    let text: Vec<String> = samples().iter().map(|(_, v)| v.to_string()).collect();
    let lists = [MAGIC, ITEMS, THEN].into_iter().flatten();
    let others = PENDING.iter().filter(|(name, _)| *name != "Magic");
    for (name, reads) in lists.chain(others) {
        if matches!(reads, Direction | Object | Keys) {
            let quoted = format!("\"{name}\"");
            assert!(text.iter().any(|v| v.contains(&quoted)), "{name}");
        }
    }
}
