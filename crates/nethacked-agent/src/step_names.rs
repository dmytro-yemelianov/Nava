//! The names `step` takes, by the milestone that added them.

/// Every action string the JSON-RPC `step` accepts; also used as the schema enum.
pub const STEP_ACTIONS: &[&str] = &[
    "move_north",
    "move_east",
    "move_south",
    "move_west",
    "move_northeast",
    "move_northwest",
    "move_southeast",
    "move_southwest",
    "wait",
    "pickup",
    "pay",
    "pray",
    "sacrifice",
    "eat",
    "cast",
    "ascend",
    "descend",
    "kick_north",
    "kick_east",
    "kick_south",
    "kick_west",
];

/// The equipment actions the JSON-RPC `step` accepts besides [`STEP_ACTIONS`]
/// (M3), also in the schema enum. The item is `index`; `text` carries what
/// `index` and `direction` cannot (`commands/m3.rs`): the ring hand of
/// `puton`, the indices of `takeoffall`, the count of `wieldcount` and
/// `quivercount`, `throw`'s shot limit, `enhance`'s skill; `quiver` and
/// `quivercount` take `index` or the `expected_item` token.
pub const M3_STEP_ACTIONS: &[&str] = &[
    "wield",
    "wear",
    "remove",
    "takeoff",
    "puton",
    "takeoffall",
    "wieldhands",
    "wieldcount",
    "quiver",
    "quiverempty",
    "quivercount",
    "swap",
    "twoweapon",
    "throw",
    "fire",
    "enhance",
];

/// The talk, rush, travel and bill actions the JSON-RPC `step` accepts besides `pay`, also in
/// the schema enum: `chat`, `run` and `rush` take `direction`, `travel` takes `x` and `y`;
/// `run<dir>` is the shifted walk key.
#[rustfmt::skip]
pub const M5C_STEP_ACTIONS: &[&str] = &[
    "chat", "run", "rush", "travel", "retravel", "inventorybill",
    "runwest", "runnorthwest", "runnorth", "runnortheast",
    "runeast", "runsoutheast", "runsouth", "runsouthwest",
];

/// The naming, dropping and picking actions the JSON-RPC `step` accepts besides
/// [`STEP_ACTIONS`] and [`M3_STEP_ACTIONS`], also in the schema enum.
/// `text` carries what `index` cannot (`commands/m4.rs`): the count, the
/// picks, the name, the letters.
pub const M4_STEP_ACTIONS: &[&str] = &[
    "drop_count",
    "pickup_some",
    "call_type",
    "name_item",
    "call_floor",
    "rename_discovery",
    "adjust",
];

/// M6A: the actions at the square underfoot, also in the schema enum.
/// `quaff` without `index` drinks from the fountain or the sink; `dip` takes
/// `text` "index:here" for the feature underfoot.
pub const M6A_STEP_ACTIONS: &[&str] = &[
    "sit",
    "force",
    "loot",
    "tip",
    "quaff",
    "dip",
    "teleport",
    "overview",
    "annotate",
    "exploremode",
];

/// M7a and M7b: the commands of magic and of items, also in the schema enum. The item is `index`,
/// the square `target`.
pub const M7_STEP_ACTIONS: &[&str] = &[
    "cast_at",
    "cast_ask",
    "turn",
    "jump",
    "monster",
    "ride",
    "spells",
    "offer",
    "engrave_with",
    "break_wand",
    "invoke",
    "eat_here",
    "tin_here",
    "terrain",
    "genocided",
    "attributes",
    "conduct",
    "vanquished",
    "chronicle",
];

/// The tools, scrolls, wands and doors, also in the schema enum: without
/// `apply` and `read` a client that keeps to the schema cannot do the
/// invocation. The item is `index`; the doors, `untrap` and `showtrap` take a
/// `direction`.
#[rustfmt::skip]
pub const TOOL_STEP_ACTIONS: &[&str] = &[
    "apply", "read", "zap_selected", "rub", "drop", "engrave", "search",
    "open_door", "close_door", "untrap", "showtrap",
];
