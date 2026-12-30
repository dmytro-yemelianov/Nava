//! What the options that only talk add to a hero on her way (hack.c, W1):
//! the lines of `mention_walls`.

use nethacked_types::Locale;

use crate::gait::Gait;
use crate::grammar::vtense;
use crate::monnam::{a_monnam_cap, monnam_cap, MonsterView};
use crate::{an, t_explain, Messages};

/// C `dirnames[]` (cmd.c), in the order of `xytodir`, with the accusative
/// after "на".
const DIR_NAMES: [(&str, &str); 8] = [
    ("west", "захід"),
    ("northwest", "північний захід"),
    ("north", "північ"),
    ("northeast", "північний схід"),
    ("east", "схід"),
    ("southeast", "південний схід"),
    ("south", "південь"),
    ("southwest", "південний захід"),
];

/// C `enum tips` (context.h), in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tip {
    Enhance,
    Swim,
    UntrapMon,
    Getpos,
}

/// The goal of a cursor's `getpos` where the question asked is another line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetposGoal {
    /// pager.c `what_is_a_location`.
    Location,
    Destination,
    Position,
    Spot,
    /// shk.c `dopay`, "Pay whom?".
    Creditor,
}

impl GetposGoal {
    // C: cmd.c dotravel; pager.c do_look; teleport.c scrolltele; apply.c use_pole
    pub fn text(self, locale: Locale) -> &'static str {
        let (en, uk) = match self {
            Self::Location => (
                "a monster, object or location",
                "чудовисько, предмет чи місце",
            ),
            Self::Destination => ("the desired destination", "бажане місце призначення"),
            Self::Position => ("the desired position", "бажану позицію"),
            Self::Spot => ("the spot to hit", "місце для удару"),
            Self::Creditor => (
                "the creature you want to pay",
                "істоту, якій хочете заплатити",
            ),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }
}

/// Where a step has brought a monster, as `mon_movement` tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovedWhere {
    NextToYou,
    Closer,
    FurtherAway,
    InTheDistance,
}

/// A line of `mention_walls` that names nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallLine {
    /// `test_move`: "You cannot pass through the bars."
    Bars,
    /// `test_move`: "A boulder blocks your path."
    Boulder,
    /// `test_move`: "You can't move diagonally out of an intact doorway."
    OutOfDoorway,
    /// `test_move`: "It's solid stone."
    SolidStone,
    /// `lookaround`: "You stop in front of the door."
    Door,
    /// `lookaround`: "The corridor widens here."
    Widens,
}

impl WallLine {
    // C: hack.c test_move, lookaround
    pub fn text(self, locale: Locale) -> &'static str {
        let (en, uk) = match self {
            Self::Bars => return Messages::cannot_pass_through_bars(locale),
            Self::OutOfDoorway => return Messages::no_diagonal_out_of_doorway(locale),
            Self::Boulder => ("A boulder blocks your path.", "Валун заступає вам дорогу."),
            Self::SolidStone => ("It's solid stone.", "Це суцільний камінь."),
            Self::Door => (
                "You stop in front of the door.",
                "Ви зупиняєтеся перед дверима.",
            ),
            Self::Widens => ("The corridor widens here.", "Тут коридор ширшає."),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }
}

impl Messages {
    /// C `msg_mon_movement` (monmove.c:33): "The giant bat flies closer."
    // C: monmove.c msg_mon_movement
    pub fn mon_movement(mon: &MonsterView, gait: Gait, to: MovedWhere, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match locale {
            Locale::En => {
                let moves = vtense(None, &Self::locomotion(gait, "move", locale));
                let to = match to {
                    MovedWhere::NextToYou => "next to you",
                    MovedWhere::Closer => "closer",
                    MovedWhere::FurtherAway => "further away",
                    MovedWhere::InTheDistance => "in the distance",
                };
                format!("{who} {moves} {to}.")
            }
            Locale::Uk => {
                let moves = Self::locomotion(gait, "рухається", locale);
                let to = match to {
                    MovedWhere::NextToYou => "поруч із вами",
                    MovedWhere::Closer => "ближче",
                    MovedWhere::FurtherAway => "далі від вас",
                    MovedWhere::InTheDistance => "вдалині",
                };
                format!("{who} {moves} {to}.")
            }
        }
    }

    /// C `handle_tip` (hack.c:1862, 1865, 1869).
    pub fn tip(tip: Tip, locale: Locale) -> &'static str {
        let (en, uk) = match tip {
            Tip::Enhance => (
                "(Tip: use the #enhance command to advance them.)",
                "(Порада: скористайтеся командою #enhance, щоб їх покращити.)",
            ),
            Tip::Swim => (
                "(Tip: use 'm' prefix to step in if you really want to.)",
                "(Порада: префікс 'm' дає ступити туди, якщо ви справді хочете.)",
            ),
            Tip::UntrapMon => (
                "(Tip: perhaps #untrap would help?)",
                "(Порада: можливо, допоможе #untrap?)",
            ),
            // C: dat/nhcore.lua show_getpos_tip, a window
            Tip::Getpos => (
                "Tip: Farlooking or selecting a map location

You are now in a \"farlook\" mode - the movement keys move the cursor,
not your character.  Game time does not advance.  This mode is used
to look around the map, or to select a location on it.

When in this mode, you can press ESC to return to normal game mode,
and pressing ? will show the key help.",
                "Порада: огляд здалеку або вибір місця на карті

Зараз ви в режимі «огляду»: клавіші руху переміщують курсор,
а не вашого персонажа.  Ігровий час не йде.  Цей режим служить, щоб
роздивитися карту або вибрати на ній місце.

У цьому режимі можна натиснути ESC, щоб повернутися до звичайної гри,
а натиснувши ?, побачити довідку щодо клавіш.",
            ),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }

    /// `test_move`: what she walks into, by its `defsyms[]` explanation.
    // C: hack.c test_move
    pub fn it_is_a(explanation: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("It's {}.", an(explanation)),
            Locale::Uk => format!("Це {}.", t_explain(explanation, locale)),
        }
    }

    /// `avoid_moving_on_trap`: `trap` is C's `trapname`.
    // C: hack.c avoid_moving_on_trap
    pub fn stop_in_front_of(trap: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You stop in front of {}.", an(trap)),
            Locale::Uk => format!("Ви зупиняєтеся: попереду {}.", t_explain(trap, locale)),
        }
    }

    /// `avoid_moving_on_liquid`, with the true liquid.
    // C: hack.c avoid_moving_on_liquid
    pub fn stop_at_the_edge(lava: bool, locale: Locale) -> &'static str {
        match (locale, lava) {
            (Locale::En, true) => "You stop at the edge of the lava.",
            (Locale::En, false) => "You stop at the edge of the water.",
            (Locale::Uk, true) => "Ви зупиняєтеся: попереду лава.",
            (Locale::Uk, false) => "Ви зупиняєтеся: попереду вода.",
        }
    }

    /// `lookaround`: a monster stops her run.
    // C: hack.c lookaround
    pub fn blocks_your_path(mon: &MonsterView, locale: Locale) -> String {
        let mon = a_monnam_cap(mon, locale);
        match locale {
            Locale::En => format!("{mon} blocks your path."),
            Locale::Uk => format!("{mon} заступає вам дорогу."),
        }
    }

    /// `move_out_of_bounds`: `dir` is C's `xytodir`.
    // C: hack.c move_out_of_bounds; cmd.c directionname
    pub fn gone_as_far(dir: usize, locale: Locale) -> String {
        let (en, uk) = DIR_NAMES[dir];
        match locale {
            Locale::En => format!("You have already gone as far {en} as possible."),
            Locale::Uk => format!("Далі на {uk} йти вже нікуди."),
        }
    }
}
