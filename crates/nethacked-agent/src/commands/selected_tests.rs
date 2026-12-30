//! `zap_selected` and `cancel_zap_selection`.

use super::*;
use nethacked_sim::{ActionAst, Coord, Direction};
use nethacked_types::SlotId;

#[test]
fn selected_parser_bounds_and_defaults_the_index() {
    let at = |index| ActionArgs {
        index,
        ..Default::default()
    };
    assert_eq!(
        parse_action("zap_selected", &at(Some(u32::MAX as usize))).unwrap(),
        ActionAst::ZapSelectedWand {
            item_index: u32::MAX,
            expected_item: None,
            dir: Direction::East,
            energy: 6,
        }
    );
    assert_eq!(
        parse_action("zap_selected", &at(Some(u32::MAX as usize + 1))).unwrap_err(),
        "zap_selected index exceeds u32 range"
    );
    assert_eq!(
        parse_action("zap_selected", &ActionArgs::default()).unwrap_err(),
        "zap_selected requires index"
    );
}

#[test]
fn selected_parser_takes_an_item_token_and_keeps_the_legacy_zap() {
    let token: SlotId =
        serde_json::from_value(serde_json::json!({"idx": 4, "version": 3})).unwrap();
    let mut args = ActionArgs {
        index: Some(0),
        expected_item: Some(token),
        direction: Some("south".into()),
        ..Default::default()
    };
    assert_eq!(
        parse_action("zap_selected", &args).unwrap(),
        ActionAst::ZapSelectedWand {
            item_index: 0,
            expected_item: Some(token),
            dir: Direction::South,
            energy: ZAP_ENERGY,
        }
    );
    args.direction = Some("up".into());
    assert_eq!(
        parse_action("zap_selected", &args).unwrap_err(),
        "invalid direction 'up'"
    );
    let legacy = ActionArgs {
        index: Some(99),
        expected_item: Some(token),
        ..Default::default()
    };
    assert_eq!(
        parse_action("zap", &legacy).unwrap(),
        ActionAst::ZapWand {
            dir: Direction::East,
            energy: 6
        }
    );
}

#[test]
fn a_malformed_item_token_is_refused() {
    use serde_json::json;
    for token in [
        json!(4),
        json!("4"),
        json!({}),
        json!({"idx":4294967296u64,"version":3}),
        json!({"idx":4,"version":4294967296u64}),
        json!({"idx":-1,"version":3}),
        json!({"idx":1.5,"version":3}),
        json!({"idx":4,"version":2}),
    ] {
        assert_eq!(
            m3::item_token(Some(&token)).unwrap_err(),
            "'expected_item' must be an item token"
        );
    }
    assert_eq!(m3::item_token(Some(&json!(null))), Ok(None));
}

#[test]
fn explicit_cancel_rejects_every_argument_and_keeps_context_only() {
    use serde_json::json;
    let player = Coord::new(10, 10);
    let args = ActionArgs {
        player,
        ..Default::default()
    };
    assert_eq!(
        parse_action("cancel_zap_selection", &args).unwrap(),
        ActionAst::CancelZapSelection
    );
    for args in [
        ActionArgs {
            index: Some(0),
            ..Default::default()
        },
        ActionArgs {
            direction: Some("east".into()),
            ..Default::default()
        },
        ActionArgs {
            target: Some((1, 1)),
            ..Default::default()
        },
        ActionArgs {
            text: Some("".into()),
            ..Default::default()
        },
        ActionArgs {
            expected_item: Some(serde_json::from_value(json!({"idx":4,"version":3})).unwrap()),
            ..Default::default()
        },
    ] {
        assert_eq!(
            parse_action("cancel_zap_selection", &args).unwrap_err(),
            "cancel_zap_selection takes no arguments"
        );
    }
}
