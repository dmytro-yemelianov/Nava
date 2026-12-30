//! M3's new action names reach the engine's "not yet" line through
//! `parse_action` and `step_named`, and take no time.
use nethacked_agent::{parse_action, ActionArgs, AgentSession};
use nethacked_i18n::{Locale, Messages};
use nethacked_sim::{ActionAst, Direction, GameEvent};
use nethacked_types::{RingHand, Skill, SlotId};

fn args(index: Option<usize>, direction: Option<&str>, text: Option<&str>) -> ActionArgs {
    ActionArgs {
        index,
        direction: direction.map(Into::into),
        text: text.map(Into::into),
        ..Default::default()
    }
}

fn first_item(s: &AgentSession) -> SlotId {
    let w = s.world();
    w.arena.items_carried_by(w.player_id)[0]
}

/// Each new name with its arguments and the action it parses to.
fn cases(item: SlotId) -> Vec<(&'static str, ActionArgs, ActionAst)> {
    let token = ActionArgs {
        expected_item: Some(item),
        ..args(None, None, Some("3"))
    };
    vec![
        (
            "puton",
            args(Some(1), None, Some("left")),
            ActionAst::PutOn {
                item: 1,
                hand: Some(RingHand::Left),
            },
        ),
        (
            "takeoffall",
            args(None, None, Some("0 2")),
            ActionAst::TakeOffAll(vec![0, 2]),
        ),
        ("wieldhands", args(None, None, None), ActionAst::WieldHands),
        (
            "wieldcount",
            args(Some(1), None, Some("2")),
            ActionAst::WieldCount { item: 1, count: 2 },
        ),
        (
            "quiverempty",
            args(None, None, None),
            ActionAst::QuiverEmpty,
        ),
        (
            "quivercount",
            token,
            ActionAst::QuiverCount { item, count: 3 },
        ),
        ("swap", args(None, None, None), ActionAst::Swap),
        ("twoweapon", args(None, None, None), ActionAst::TwoWeapon),
        (
            "throw",
            args(Some(0), Some("east"), Some("2")),
            ActionAst::Throw {
                item: 0,
                count: None,
                shotlimit: Some(2),
                dir: Some(Direction::East),
            },
        ),
        (
            "enhance",
            args(None, None, Some("long sword")),
            ActionAst::Enhance(Skill::LongSword),
        ),
    ]
}

#[test]
fn new_names_parse() {
    let s = AgentSession::new(42).unwrap();
    for (name, a, want) in cases(first_item(&s)) {
        assert_eq!(parse_action(name, &a).unwrap(), want, "{name}");
    }
    // The wasm `step` form: the item and the rest in one string.
    let one = |name, text| parse_action(name, &args(None, None, Some(text))).unwrap();
    assert_eq!(
        one("wieldcount", "2 5"),
        ActionAst::WieldCount { item: 2, count: 5 }
    );
    assert_eq!(
        one("throw", "1 west"),
        ActionAst::Throw {
            item: 1,
            count: None,
            shotlimit: None,
            dir: Some(Direction::West)
        }
    );
    assert_eq!(
        one("enhance", "martial_arts"),
        ActionAst::Enhance(Skill::BareHanded)
    );
    assert_eq!(
        one("enhance", "P_BARE_HANDED_COMBAT"),
        ActionAst::Enhance(Skill::BareHanded)
    );
    assert!(parse_action("wieldcount", &args(Some(1), None, None)).is_err());
    assert!(parse_action("throw", &args(Some(1), None, None)).is_err());
    assert!(parse_action("puton", &args(Some(1), None, Some("middle"))).is_err());
    assert!(parse_action("quivercount", &args(None, None, Some("2"))).is_err());
    assert!(parse_action("enhance", &args(None, None, Some("juggling"))).is_err());
    // A1: `takeoff` is C's `T` (dotakeoff), `remove` its `R` (doremring).
    assert_eq!(
        parse_action("takeoff", &args(Some(3), None, None)).unwrap(),
        ActionAst::TakeOff(3)
    );
    assert_eq!(
        parse_action("remove", &args(Some(3), None, None)).unwrap(),
        ActionAst::Remove(3)
    );
}

#[test]
fn new_names_step_and_take_no_time() {
    let not_yet = Messages::not_yet(Locale::En);
    let mut s = AgentSession::new(42).unwrap();
    for (name, a, _) in cases(first_item(&s)) {
        let turn = s.world().scheduler.turn;
        let logged = s.world().event_log.len();
        s.step_named(name, &a).expect(name);
        // K2 ported the wielding names, K3 `throw`: they run C's code,
        // with its time.
        let ported = [
            "wieldhands",
            "wieldcount",
            "quiverempty",
            "quivercount",
            "swap",
            "twoweapon",
            "throw",
        ];
        // M3 S3: `P` and `A` are C's (sim wear_tests).
        if ported.contains(&name) || matches!(name, "puton" | "takeoffall") {
            continue;
        }
        assert_eq!(s.world().scheduler.turn, turn, "{name} took time");
        let new: Vec<_> = s.world().event_log.iter().skip(logged).collect();
        let stub = [GameEvent::LogMessage {
            text: not_yet.into(),
        }];
        // K1: `#enhance` is C's; a new hero has nothing to advance.
        let want: &[GameEvent] = if name == "enhance" { &[] } else { &stub };
        assert_eq!(new, want.iter().collect::<Vec<_>>(), "{name}");
    }
}
