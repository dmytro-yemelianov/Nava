//! The hero's rooms, C's `context` and the globals of `mklev.c`, `rect.c` and `hack.c` that the
//! shop, temple, vault and travel cards read (X1). Every default is C's value at the start of a
//! game, so a default is not written to a save.

use nethacked_arena::ActorId;
use nethacked_dungeon::room::MAXNROFROOMS;
use nethacked_types::{Coord, Tile, TrapType};
use serde::{Deserialize, Serialize};

/// C's `u.urooms` family (you.h:384-390), `u.uinvault` (you.h:490) and the travel goal
/// `u.tx`, `u.ty` (you.h:369). Each list holds `roomno + 3` values, 0 ending it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeroRooms {
    /// `u.urooms`: the rooms the hero is in.
    pub urooms: [u8; 5],
    /// `u.urooms0`: the same, for the previous position.
    pub urooms0: [u8; 5],
    /// `u.uentered`: the rooms entered this turn.
    pub uentered: [u8; 5],
    /// `u.ushops`: the shops she is in.
    pub ushops: [u8; 5],
    /// `u.ushops0`: the shops she was in.
    pub ushops0: [u8; 5],
    /// `u.ushops_entered`: the shops entered this turn.
    pub ushops_entered: [u8; 5],
    /// `u.ushops_left`: the shops left this turn.
    pub ushops_left: [u8; 5],
    /// `empty_shops`, `u_entered_shop`'s static (shk.c:753): the shops she was in when she
    /// last found one deserted, which she is not told of again. A static: not saved.
    #[serde(skip)]
    pub empty_shops: [u8; 5],
    /// `pickmovetime`, `pick_pick`'s static (shk.c:923): the move in which a shopkeeper last
    /// saw her pick up a pick. A static: not saved.
    #[serde(skip)]
    pub pickmovetime: u64,
    /// `credit_snap`, `credit_report`'s static (shk.c:632): the credit, the debit and the loan
    /// before (`[0]`) and now (`[1]`). A static: not saved.
    #[serde(skip)]
    pub credit_snap: [[i64; 3]; 2],
    /// `ga.auto_credit` (decl.h): she takes credit for the rest of what she drops. Set and
    /// cleared inside one command: not saved.
    #[serde(skip)]
    pub auto_credit: bool,
    /// `gr.repo` (decl.h): the shopkeeper who takes a dead hero's things and where they go. Used
    /// at the end of a game: not saved.
    #[serde(skip)]
    pub repo: Option<(ActorId, Coord)>,
    /// `u.uinvault`: the moves spent in a vault.
    pub uinvault: i32,
    /// `u.tx`, `u.ty`: the destination of travel.
    pub tx: i16,
    pub ty: i16,
}

impl HeroRooms {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// C's `context` (context.h:146-167) as far as running and travel read it, and the other
/// globals of `hack.c` and `shk.c` the shops' cards share.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MoveContext {
    /// `context.run`: 0 `h`, 1 `H`, 2 `fh`, 3 `FH`, 4 to 7 `ff` and `FF`, 8 travel.
    pub run: u8,
    /// `context.travel`: find the way automatically to `u.tx`, `u.ty`.
    pub travel: bool,
    /// `context.travel1`: the first travel step.
    pub travel1: bool,
    /// `context.nopick`: do not pick up objects.
    pub nopick: bool,
    /// `context.mv`.
    pub mv: bool,
    /// The command is a journey: gold may be picked up at its end (comfort rules).
    #[serde(skip)]
    pub journey: bool,
    /// The command `explore` at work (comfort rules). It ends within its own step.
    #[serde(skip)]
    pub(crate) explore: Option<Box<crate::explore::Exploring>>,
    /// `iflags.travelcc`: the travel cache, `(-1, -1)` when empty (the default is `(0, 0)`).
    pub travelcc: (i16, i16),
    /// `gt.travelmap`: the squares travel has marked, `None` until `findtravelpath` makes it.
    pub travelmap: Option<Vec<Vec<bool>>>,
    /// `domove_attempting` (decl.h:311).
    pub domove_attempting: i64,
    /// `gf.followmsg` (decl.h:390): the last time of the shopkeeper's follow message.
    pub followmsg: i64,
    /// `gv.vault_x`, `gv.vault_y` (decl.h:1003): where `mklev` put the vault.
    pub vault_x: i16,
    pub vault_y: i16,
    /// The key that picked the last square (C `getpos`'s result).
    pub picked: nethacked_core::ast::PickKey,
    /// `gs.sell_response` and `gs.sell_how` (decl.h): what the hero answered to an offer.
    pub sell_response: i8,
    pub sell_how: i8,
    /// `iflags.suppress_price`: a price is not shown while it is set.
    pub suppress_price: i32,
    /// `gp.puzzling_ilets`, while a list of names tells the sexes of corpses.
    #[serde(skip)]
    pub(crate) puzzling: Option<crate::objnam::PuzzlingLetters>,
    /// `iflags.in_lava_effects`, while the lava burns her pack and her, until
    /// `safe_teleds` has taken her out of it. No step ends while it is set.
    #[serde(skip)]
    pub in_lava_effects: bool,
    /// The statics of `spoteffects`, while it works on a square.
    #[serde(skip)]
    pub spot: Option<SpotGuard>,
    /// C's `u.umoved` where it is no step's own: she pulls at the lava that
    /// holds her (hack.c:1629) or falls into the trap she disarms
    /// (trap.c:5410); and of a step whose energy waits in a question it came
    /// to (a trap that asks where to go), until the answer pays that energy.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub umoved: bool,
    /// C `svc.context.tips`: a bit for each [`crate::tips::Tip`] told.
    #[serde(skip_serializing_if = "super::is_zero_u32")]
    pub tips: u32,
    /// C `a11y.mon_notices_blocked`: she notices no monster while it is not 0.
    #[serde(skip)]
    pub mon_notices_blocked: u32,
    /// The legend a new game opens with (C `com_pager("legacy")`), once it has begun.
    #[serde(skip)]
    pub legend: Vec<String>,
    /// The line `^P` gets for the legend (C `putmsghistory` of its synopsis).
    #[serde(skip)]
    pub legend_synopsis: Option<String>,
    /// C `ga.already_found_flag` and `gd.did_nothing_flag`: `cmd_safety_prevention` told of
    /// the prefix, for a search and for a rest (never saved).
    #[serde(skip)]
    pub prefix_told: [bool; 2],
    /// The pending question wants a whole word (cmd.c `paranoid_ynq`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<crate::question::WholeWord>,
    /// What the hero was told last of the ground, and of what lies on it.
    #[serde(skip)]
    pub told: GroundTold,
}

/// What C keeps between the looks at the hero's square. None of it is saved, as in C.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundTold {
    /// `iflags.prev_decor`: the terrain (rm.h `levl_typ_types`) that `describe_decor` saw last.
    pub prev_decor: u8,
    /// `iflags.defer_decor`: the description waits until she has tripped.
    pub defer_decor: bool,
    /// `gd.decor_fumble_override` and `gd.decor_levitate_override`, during `force_decor`.
    pub fumble_override: bool,
    pub levitate_override: bool,
    /// `autopick_testobj`'s static `costly`.
    pub costly: bool,
    /// `ga.A_first_hint` and `ga.A_second_hint`: the lines under `A` of the menu of kinds.
    pub hinted: [bool; 2],
    /// The window of a pile that `check_here` showed, until the interface takes it.
    pub window: Vec<String>,
    /// The lines of the pickup at the start of a game, which C shows after those of the moon:
    /// [`crate::SimulationWorld::start_session`] tells them, or, for a hero who may be made
    /// again, the answer that keeps her.
    pub start: Vec<crate::events::GameEvent>,
}

/// C's statics of `spoteffects`, which keep it from the hero's square a second
/// time while it works on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpotGuard {
    /// `spotloc`.
    pub at: Coord,
    /// `spotterrain`.
    pub terrain: std::mem::Discriminant<Tile>,
    /// `spottrap` and `spottraptyp`, while the trap springs.
    pub trap: Option<TrapType>,
}

impl MoveContext {
    pub fn is_default(&self) -> bool {
        let told = GroundTold::default(); // not saved
        Self {
            told,
            ..self.clone()
        } == Self::default()
    }
}

/// C's `NhRect` (rect.h:8): a free rectangle of the level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NhRect {
    pub lx: i16,
    pub ly: i16,
    pub hx: i16,
    pub hy: i16,
}

/// The globals of level making: `gs.smeq` (decl.h:849), `gm.made_branch` (decl.h:616),
/// and rect.c's `rect`, `n_rects` and `rect_cnt` (rect.c:19-21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MklevGlobals {
    /// `gs.smeq[MAXNROFROOMS + 1]`: which rooms are joined.
    pub smeq: Vec<i8>,
    /// `gm.made_branch`: used only during level creation.
    pub made_branch: bool,
    /// rect.c `rect`: the free rectangles; `n_rects` is its length.
    pub rect: Vec<NhRect>,
    /// rect.c `rect_cnt`.
    pub rect_cnt: i32,
}

impl Default for MklevGlobals {
    fn default() -> Self {
        Self {
            smeq: vec![0; MAXNROFROOMS + 1],
            made_branch: false,
            rect: Vec::new(),
            rect_cnt: 0,
        }
    }
}

impl MklevGlobals {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// rect.c `n_rects`.
    pub fn n_rects(&self) -> usize {
        self.rect.len()
    }
}
