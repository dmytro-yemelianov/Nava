//! [`Command`]: the player's commands.

use nethacked_types::Direction;
use serde::{Deserialize, Serialize};

/// A player command, as the keys of the C command table name them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Command {
    Move(Direction),
    Wait,
    Search,
    Pickup,
    Drop,
    Wield,
    /// C `doswapweapon`.
    Swap,
    /// C `dotwoweapon`.
    TwoWeapon,
    Wear,
    PutOn,
    TakeOff,
    /// C `doddoremarm`.
    TakeOffAll,
    Remove,
    Quaff,
    /// C `dodip`.
    Dip,
    /// C `dosit` (`#sit`, M-s).
    Sit,
    /// C `doforce` (`#force`, M-f).
    Force,
    /// C `doloot` (`#loot`, M-l).
    Loot,
    /// C `dotip` (`#tip`, M-T).
    Tip,
    /// C `dotelecmd` (`#teleport`, ^T).
    Teleport,
    Read,
    Eat,
    Apply,
    Rub,
    Zap,
    Fire,
    /// C `dothrow`.
    Throw,
    Kick,
    /// C `do_fight` (`F`): the way is asked, C takes it as the next key.
    Fight,
    Open,
    Close,
    Untrap,
    /// C `doidtrap` (`^`, "showtrap").
    ShowTrap,
    Engrave,
    Pray,
    Pay,
    /// C `dotalk` (M-c), `do_run` (`G`), `do_rush` (`g`), `do_run_<dir>` (a shifted walk key),
    /// `dotravel` (`_`), `doretravel` (`^_`) and `dotypeinv` with `u` (the shop's bill).
    Chat,
    Run,
    Rush,
    ShiftMove(Direction),
    /// C `do_rush_<dir>` (`#rush<dir>`, the control key of the way).
    RushMove(Direction),
    Travel,
    Retravel,
    /// `explore`, of the comfort rules alone (C has no such command).
    Explore,
    InventoryBill,
    Offer,
    /// C `doinvoke` (`#invoke`, M-i).
    Invoke,
    /// Eat what lies here (C `floorfood`).
    #[serde(rename = "eat_here")]
    EatHere,
    /// Tin what lies here.
    #[serde(rename = "tin_here")]
    TinHere,
    /// C `doterrain` (`#terrain`).
    Terrain,
    /// C `dogenocided` (`#genocided`).
    Genocided,
    /// C `doattributes` (`^X`).
    Attributes,
    /// C `doconduct` (`#conduct`).
    Conduct,
    /// C `dovanquished` (`#vanquished`).
    Vanquished,
    /// C `do_gamelog` (`#chronicle`).
    Chronicle,
    Up,
    Down,
    Cast,
    /// C `dojump` (`#jump`, M-j): the engine asks where.
    Jump,
    /// C `doturn` (`#turn`, M-t).
    Turn,
    /// C `dovspell` (`+`, "showspells"): the known spells.
    KnownSpells,
    Quiver,
    /// C `enhance_weapon_skill`.
    Enhance,
    Ride,
    /// C `domonability` (`#monster`, M-m).
    Monster,
    Inventory,
    /// C `dodiscovered` (`\`, "known").
    Discoveries,
    /// C `doclassdisco` (`` ` ``, "knownclass").
    ClassDiscoveries,
    /// C `docallcmd` (`C`, "call").
    Call,
    /// C `docallcmd` (`#name`, M-n).
    Name,
    /// C `dooverview` (`^O`).
    Overview,
    /// C `enter_explore_mode` (`#exploremode`, M-X).
    ExploreMode,
    /// C `donamelevel` (`#annotate`, M-A).
    Annotate,
    /// C `doorganize` (`#adjust`, M-a).
    Adjust,
    /// C `dotypeinv` (`I`, "inventtype").
    InventType,
    Look,
    Glance,
    WhatIs,
    PrevMsg,
    /// C `doprinuse`: everything worn or wielded.
    SeeAll,
    /// C `doprwep`.
    SeeWeapon,
    /// C `doprarm`.
    SeeArmor,
    /// C `doprring`.
    SeeRings,
    /// C `dopramulet`.
    SeeAmulet,
    /// C `doprtool`.
    SeeTools,
    /// C `dosave`.
    Save,
    /// C `#quit` (`end.c done2`).
    Quit,
    /// Continue the end flow (C `done` disclosure).
    Disclose,
    /// Answer the question the engine waits on (`pending_question`).
    Answer,
    /// A count digit, 0 to 9 (C `cmd.c parse`, number_pad off).
    Count(u8),
    /// The `m` prefix before the next command; twice cancels it (C `do_reqmenu`).
    Reqmenu,
    /// C `doset_simple`.
    Options,
    /// C `dotogglepickup`.
    Autopickup,
    /// C `doddrop`.
    Droptype,
    /// C `doprgold`.
    Showgold,
    /// C `dowipe`.
    Wipe,
    /// C `dolookaround`.
    Lookaround,
    /// C `dohelp`.
    Help,
    /// C `dowhatdoes`.
    Whatdoes,
    /// C `doversion`.
    Versionshort,
    /// C `doextversion` (`#version`, M-v).
    Version,
    /// C `doset` (`#optionsfull`).
    OptionsFull,
    /// C `doextlist` (`#?`, M-?).
    ExtendedList,
    /// C `dohistory`.
    History,
    /// C `do_repeat`.
    Repeat,
    /// C `doperminv` (`|`): the permanent window scrolls.
    Perminv,
    /// C `itemactions` of the carried object.
    Itemmenu(usize),
    /// C `doherecmdmenu`.
    Herecmdmenu,
    /// C `dotherecmdmenu`.
    Therecmdmenu,
}
