//! The replay of C oracle traces (`tests/oracle`): the loader, the compares and the
//! replays. The trace's parser and the replay tape are the engine's
//! (`nethacked_sim::oracle`, feature `oracle`), and are named here too. Tests only.

pub use nethacked_sim::oracle::*;

mod adapters;
mod attack_fields;
mod block;
mod calls;
mod choice;
mod compare;
mod deeds;
mod endgame;
mod ending;
mod excuses;
mod header;
mod hero;
mod hero_forms;
mod hero_magic;
mod hero_state;
pub mod isaac64;
mod level;
mod levels;
mod loader;
mod looks;
mod mhitm_rows;
mod mon_fields;
mod monsters;
mod objects;
mod past;
mod risings;
mod rooms;
mod shop_state;
mod sq_things;
mod staged;
mod state;
mod tables;
mod terrain;
mod turns;
mod words;

#[cfg(test)]
mod tests;

pub use adapters::stub_call;
pub use attack_fields::floor_order;
pub use block::block_of;
pub use calls::{
    replay_calls, CallArgs, CallDiff, CallOutcome, CallReport, CallRet, Diff, DiffKind,
};
pub use choice::{replay_choice, replay_role_init};
pub use compare::level_diff;
pub use ending::{
    bones_saved_diff, compared_lines, end_log, is_end_question, ready_end, record_after, EndLog,
};
pub use header::hero_from_header;
pub use hero::{hero_diff, hero_fields, SKIPPED_HERO_FIELDS};
pub use level::{sq_diff, sq_fields};
pub use levels::{
    level_diffs, replay_dungeon, replay_dungeon_with, replay_level, replay_level_with, DungeonGame,
    LevelMode, LevelReport, LevelTrace, Made, Mark, Reach, Seg,
};
pub use loader::{mon_by_id, world_from_trace, world_with_skipped, Loader};
pub use mhitm_rows::{load_mhitm_table, replay_mhitm, MhitmRow};
pub use mon_fields::SKIPPED_MON_FIELDS;
pub use monsters::{mon_diff, mon_fields, MonLine};
pub use objects::SKIPPED_OBJ_FIELDS;
pub use state::{plane, Fields, StateLine};
pub use tables::{load_table, SightRow, Table, TableGroup};
pub use turns::{
    replay_turns, replay_turns_ending, replay_turns_from, Ending, TurnDiff, TurnReport,
};
