//! Agent and LLM Interfaces for NetHackED.
//!
//! Provides structured observations, ASCII viewport rendering, JSON-RPC streaming,
//! Model Context Protocol (MCP) server support, and automated evaluation arena.

mod actions;
mod again;
pub mod arena;
mod arms;
pub mod ascii;
pub mod batch;
pub mod bones;
mod bot_step;
pub mod calc;
mod click;
pub mod command;
pub mod commands;
pub mod conducts;
mod count;
mod dress;
mod dumplog;
pub mod effects;
mod ending;
mod endpages;
mod filters;
mod getobj;
pub mod getpos_keys;
mod here;
pub mod host_store;
mod host_time;
pub mod jsonrpc;
pub mod kept;
pub mod keymap;
mod look;
pub mod mcp;
mod mcp_options;
mod menus;
mod message_types;
pub mod messages;
mod naming;
pub mod observation;
mod pad;
mod pettype;
mod question;
mod queue;
mod rip;
pub mod rpc;
pub mod save;
pub mod scene;
mod scene_detect;
mod scene_effects;
mod scene_hero;
mod scene_look;
mod scene_state;
pub mod screen;
pub mod session;
pub mod stage;
mod stage_goto;
mod stage_hero;
mod stage_monster;
mod stage_question;
mod stage_rooms;
mod stage_terrain;
mod standing;
mod things;
mod yn;
pub use getpos_keys::{goodpos_cell, CursorStep, GetposCursor, MarkStyle};
pub use pad::PadKey;
pub use pettype::{choose_new_game, parse_new_game, parse_pettype};
pub use standing::Standing;
pub use things::Thing;
pub use yn::{yn_key, yn_line};
pub mod chooser;
pub mod status;
pub mod stdio;
mod topten;
mod valuables;
mod view;

#[cfg(not(target_arch = "wasm32"))]
pub mod graphql;
#[cfg(not(target_arch = "wasm32"))]
mod graphql_actor;
#[cfg(not(target_arch = "wasm32"))]
mod graphql_types;

#[cfg(not(target_arch = "wasm32"))]
pub mod netconfig;

#[cfg(feature = "staging")]
pub use arena::AgentPolicy;
pub use arena::{
    run_evaluation_suite, run_game_with_trajectory, run_seed_games, run_seed_games_with_ruleset,
    run_single_game, run_single_game_with_ruleset, summarize, ArenaSummary, BenchmarkReport,
    PetTesterTacticalPolicy, PolicyStats, RandomPolicy, RunResult, SpeedrunPolicy, SurvivalPolicy,
    TrajectoryRecording, TrajectoryStep,
};
pub use ascii::render_ascii_map;
pub use chooser::{Chooser, ChooserLine, ChooserStep, ChooserView};
pub use command::{
    inventory_letter, Answer, Command, EndSummary, ItemChoice, MenuItem, MenuMode, Prompt,
    PromptKind, Reply,
};
pub use commands::{parse_action, parse_character, role_of, ActionArgs, ZAP_ENERGY};
pub use getobj::{Answers, Fit, ItemPick};
pub use host_store::{score_list, scores_asked, BonesChange, HostFiles};
pub use jsonrpc::{handle_jsonrpc_request, run_jsonrpc_server};
pub use kept::KeptOptions;
pub use keymap::{
    command_for_key, command_for_name, command_help, default_keymap, direction_for_key,
    unknown_command_text,
};
pub use look::CursorTip;
pub use mcp::{handle_mcp_request, run_mcp_server};
pub use menus::window::{MenuStep, MenuWindow};
pub use messages::{messages_for, pack_messages, step_messages, MessageRing};
pub use naming::{DiscoveryRow, InventoryRow};
pub use observation::{ActorObservation, GameObservation, TileInspection};
#[doc(hidden)]
pub use question::reply_of as question_reply_for_test;
pub use question::QUESTION_STEP_ACTIONS;
pub use save::SAVE_FORMAT_VERSION;
pub use screen::{Cell, CellKind, Screen};
pub use session::AgentSession;
pub use status::{BarSpan, HpBar, Status, StatusLines};
pub use topten::{insert_entry, parse_record, prscore, record_text, TopTenEntry};
pub use view::{PackRow, View};

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_sim::ActionAst;
    use serde_json::json;

    #[test]
    fn test_agent_session_observation() {
        let session = AgentSession::new(42).unwrap();
        let obs = session.get_observation();

        assert_eq!(obs.turn, 1);
        assert_eq!(obs.player_hp, 16); // C u_init: role infix + race infix (Valkyrie 14 + human 2)
        assert!(!obs.ascii_map.is_empty());
        assert!(!obs.is_game_over);
    }

    #[test]
    fn test_agent_session_step() {
        let mut session = AgentSession::new(42).unwrap();
        let next_obs = session.step(ActionAst::Wait).unwrap();

        assert_eq!(next_obs.turn, 2);
    }

    #[test]
    fn test_mcp_initialize_and_tools_list() {
        let mut session = AgentSession::new(42).unwrap();

        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        })
        .to_string();

        let resp = mcp::handle_mcp_request(&mut session, &init_req).unwrap();
        assert_eq!(resp["result"]["serverInfo"]["name"], "nethacked-mcp");

        let list_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        })
        .to_string();

        let resp2 = mcp::handle_mcp_request(&mut session, &list_req).unwrap();
        let tools = resp2["result"]["tools"].as_array().unwrap();
        assert!(tools
            .iter()
            .any(|t| t["name"] == "nethacked_get_observation"));
        assert!(tools.iter().any(|t| t["name"] == "nethacked_step"));
    }

    #[test]
    fn test_mcp_tool_call_observation() {
        let mut session = AgentSession::new(42).unwrap();

        let call_req = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "nethacked_get_observation",
                "arguments": {}
            }
        })
        .to_string();

        let resp = mcp::handle_mcp_request(&mut session, &call_req).unwrap();
        let content_text = resp["result"]["content"][0]["text"].as_str().unwrap();
        assert!(content_text.contains("player_hp"));
    }
}
