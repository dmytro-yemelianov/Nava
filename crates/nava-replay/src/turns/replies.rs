//! The answers C was given, as the engine's replies to its pending questions.

use nava_arena::ItemId;
use nava_core::ast::PickKey;
use nava_core::Reply;
use nava_sim::replay_access::{ItemsViewAccess, MagicViewAccess};

use super::look_keys::place_of;
use nava_sim::question::{AskForm, AskQuestion};
use nava_sim::question::{
    ItemsAsk, ItemsQuestion, LootQuestion, LootStage, LootStep, MagicAsk, MagicQuestion,
    MonsterQuestion, MusicStage, PagesAsk, PagesQuestion, PendingQuestion, QuestionKind,
    QuestionRow, TeleportQuestion, TeleportStage, Then, TipQuestion, TipStage, UntrapStage,
};
use nava_sim::world::SimulationWorld;

/// Whether the scene stops at the question with the `answers` it has left.
pub(super) fn scene_is_over(world: &SimulationWorld, answers: &[String]) -> bool {
    // a letter was the command's, which had asked for it
    let decides = |a: &String| a.starts_with("line ") || ["yn y", "yn n", "yn q"].contains(&&**a);
    if world.asks_die() && !answers.iter().any(decides) {
        return true;
    }
    // the script of the scene stopped at it
    let debug =
        matches!(&world.pending, Some(PendingQuestion::Ask(q)) if matches!(q.then, Then::Debug(_)));
    debug && answers.is_empty()
}

/// The next of C's `answers` as the reply to a pending question of a shop, a dig or a lock; `None` when none is
/// pending. C read Escape where it was given no more.
pub(super) fn shop_reply<'a>(
    world: &SimulationWorld,
    answers: &mut std::slice::Iter<'a, String>,
) -> Option<Reply> {
    if scene_is_over(world, answers.as_slice()) {
        return None;
    }
    let q = match &world.pending {
        Some(_) if world.move_ctx.word.is_some() => return Some(line_reply(answers)),
        Some(PendingQuestion::Items(q)) => return Some(items_reply(q, answers)),
        Some(PendingQuestion::Pay(q)) => q,
        Some(PendingQuestion::Loot(q)) => return Some(loot_reply(q, world, answers)),
        Some(PendingQuestion::Tip(q)) => return Some(tip_reply(q, answers)),
        Some(PendingQuestion::Magic(MagicQuestion {
            ask: MagicAsk::AddToEngraving { .. },
            ..
        })) => {
            answers.next(); // what she writes with
            return yes_no_quit(answers);
        }
        Some(q @ (PendingQuestion::Ask(_) | PendingQuestion::Sell(_))) => {
            return ask_or_sell_reply(q, answers)
        }
        Some(q) if asks_ynq(q) => return yes_no_quit(answers),
        Some(q) if asks_a_line(q) => return Some(line_reply(answers)),
        Some(q) if asks_a_key(q) => return Some(key_reply(answers)),
        Some(
            PendingQuestion::Trap(_)
            | PendingQuestion::Feature(_)
            | PendingQuestion::Candle(_)
            | PendingQuestion::Climb(_)
            | PendingQuestion::Attack(_)
            | PendingQuestion::Teleport(_)
            | PendingQuestion::Magic(MagicQuestion {
                ask:
                    MagicAsk::Become { .. }
                    | MagicAsk::WereChange { .. }
                    | MagicAsk::RemainBeast
                    | MagicAsk::ForceKind { .. },
                ..
            }),
        ) => {
            return Some(match answers.next().map(String::as_str) {
                Some("yn y") => Reply::Yes,
                _ => Reply::No,
            });
        }
        Some(PendingQuestion::Magic(MagicQuestion {
            ask: MagicAsk::WriteWhat { paper, .. },
            ..
        })) => return Some(write_reply(*paper == ItemId::default(), answers)),
        Some(PendingQuestion::Magic(q)) => return Some(magic_reply(q, answers)),
        Some(PendingQuestion::Position(_)) => return Some(position_reply(answers)),
        Some(PendingQuestion::Pages(q)) => return Some(pages_reply(q, answers)),
        Some(PendingQuestion::Identify(q)) => return Some(picked_rows(&q.rows, answers)),
        _ => return None,
    };
    Some(bills_reply(&q.rows, answers))
}

/// The bills picked by their letters.
fn bills_reply(rows: &[QuestionRow], answers: &mut std::slice::Iter<'_, String>) -> Reply {
    let Some(letters) = answers.next().and_then(|a| a.strip_prefix("pick ")) else {
        return Reply::Quit;
    };
    let picked = |(_, r): &(usize, &QuestionRow)| letters.contains(r.letter);
    let rows = rows.iter().enumerate().filter(picked);
    Reply::Picks(rows.map(|(i, _)| (i, 0)).collect())
}

/// The Oracle's two offers, or the menu of the sort order.
// C: rumors.c doconsult; insight.c set_vanq_order
fn pages_reply<'a>(q: &PagesQuestion, answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    match q.ask {
        PagesAsk::Consult { .. } => yes_no_quit(answers).unwrap_or(Reply::Quit),
        PagesAsk::SortOrder { .. } => match answers.next() {
            Some(a) if a.starts_with("pick") => picked_rows(&q.rows, &mut std::iter::once(a)),
            _ => Reply::Quit, // the menu was escaped
        },
    }
}

/// The answer to a question of M7b's commands and items, by its kind: C's
/// `yn`, `getlin`, `getobj`, `getdir`, menu or cursor.
fn items_reply<'a>(q: &ItemsQuestion, answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    match q.view().kind {
        QuestionKind::Menu => match picked_rows(&q.rows, answers) {
            // a row of explore or debug mode, which the engine does not offer
            Reply::Picks(none) if none.is_empty() => Reply::Quit,
            picks => picks,
        },
        QuestionKind::Position => position_reply(answers),
        QuestionKind::Text => {
            // a symbol of the crystal ball may be typed as a line
            let typed = answers.next();
            let typed = typed.and_then(|a| a.strip_prefix("yn ").or(a.strip_prefix("line ")));
            typed.map_or(Reply::Quit, typed_line)
        }
        // "Continue eating?" and the like take no `q`: C reads it as no
        _ if !matches!(q.ask, ItemsAsk::Floor { .. }) => match answers.next() {
            Some(a) if a == "yn y" => Reply::Yes,
            _ => Reply::No,
        },
        _ => yes_no_quit(answers).unwrap_or(Reply::Quit),
    }
}

/// The rows of a menu whose letters, or words, C was given: none when it was left.
/// Letters come in the order typed, as the recorder's driver gives them.
fn picked_rows<'a>(rows: &[QuestionRow], answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    let answer = answers.next().map_or("", String::as_str);
    let words = answer.strip_prefix("pickrow ");
    // C's getobj asks for a letter where the engine lists the pack
    let letter = answer.strip_prefix("yn ").filter(|key| *key != "\\e");
    if let Some(keys) = answer.strip_prefix("pick ").or(letter) {
        let row = |key| rows.iter().position(|r| r.letter == key);
        let typed = counted_letters(keys).into_iter();
        return Reply::Picks(typed.filter_map(|(k, n)| Some((row(k)?, n))).collect());
    }
    let named = rows.iter().enumerate();
    let named = named.filter(|(_, r)| words.is_some_and(|w| r.text.contains(w)));
    Reply::Picks(named.map(|(i, _)| (i, 0)).collect())
}

/// The letters of a menu's `pick`, each with the count typed before it, 0 for none.
fn counted_letters(keys: &str) -> Vec<(char, u32)> {
    let mut count = 0;
    let mut picks = Vec::new();
    for c in keys.chars() {
        match c.to_digit(10) {
            Some(d) => count = count * 10 + d,
            None => picks.push((c, std::mem::take(&mut count))),
        }
    }
    picks
}

/// Whether C's `getlin` asks `q`.
fn asks_a_line(q: &PendingQuestion) -> bool {
    matches!(
        q,
        PendingQuestion::Monster(MonsterQuestion {
            kind: QuestionKind::Text,
            ..
        }) | PendingQuestion::Magic(MagicQuestion {
            ask: MagicAsk::BecomeKind { .. }
                | MagicAsk::EngraveWhat { .. }
                | MagicAsk::CreateKind { .. },
            ..
        }) | PendingQuestion::Priest(_)
            | PendingQuestion::Call(_)
            | PendingQuestion::Wish(_)
            | PendingQuestion::Annotate(_)
            | PendingQuestion::Music(_)
            | PendingQuestion::Teleport(TeleportQuestion {
                stage: TeleportStage::Level { .. },
                ..
            })
    )
}

/// The line C was given; its Escape is one that starts with that character.
fn typed_line(line: &str) -> Reply {
    match line.strip_prefix('\u{1b}') {
        Some(_) => Reply::Quit,
        None => Reply::Text(line.into()),
    }
}

/// The answer to a question of magic, by its kind.
fn magic_reply<'a>(q: &MagicQuestion, answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    match q.view().kind {
        QuestionKind::Position => position_reply(answers),
        QuestionKind::Text => {
            let key = answers.next().filter(|a| *a != "yn \\e");
            let key = key.and_then(|a| a.strip_prefix("yn ").or(a.strip_prefix("line ")));
            key.map_or(Reply::Quit, typed_line)
        }
        QuestionKind::Menu => match picked_rows(&q.rows, answers) {
            // a row of explore or debug mode, which the engine does not offer
            Reply::Picks(none) if none.is_empty() => Reply::Quit,
            picks => picks,
        },
        _ => yes_no_quit(answers).unwrap_or(Reply::Quit),
    }
}

/// The paper by its letter, then what to write on it.
fn write_reply<'a>(paper: bool, answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    let prefix = if paper { "yn " } else { "line " };
    let typed = answers.next().and_then(|a| a.strip_prefix(prefix));
    typed.map_or(Reply::Quit, |t| Reply::Text(t.into()))
}

/// C's getpos: the place it was given.
fn position_reply<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    let answer = answers.find_map(|a| Some((place_of(a)?, a.rsplit(' ').next())));
    match answer {
        Some((at, Some(","))) => Reply::Pick(at, PickKey::Quick),
        Some((at, Some(";"))) => Reply::Pick(at, PickKey::Once),
        Some((at, Some(":"))) => Reply::Pick(at, PickKey::Verbose),
        Some((at, _)) => Reply::Position(at),
        None => Reply::Quit,
    }
}

/// Whether C reads one key for this: a direction, or a letter of the pack.
fn asks_a_key(q: &PendingQuestion) -> bool {
    matches!(
        q,
        PendingQuestion::Direction(_) | PendingQuestion::Untrap(_) | PendingQuestion::Charge(_)
    )
}

/// Whether C asks this with `ynq` or `ynaq`.
/// C's getlin, after the direction of a #chat.
fn line_reply<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    let typed = answers.find_map(|a| a.strip_prefix("line "));
    typed.map_or(Reply::Quit, typed_line)
}

/// C's getlin, or its yn_function with a letter or a count.
fn key_or_line<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    let typed = answers.next();
    let typed = typed.and_then(|a| a.strip_prefix("yn ").or(a.strip_prefix("line ")));
    typed.map_or(Reply::Quit, typed_line)
}

/// The general question or a shop's offer.
fn ask_or_sell_reply<'a>(
    q: &PendingQuestion,
    answers: &mut impl Iterator<Item = &'a String>,
) -> Option<Reply> {
    match q {
        PendingQuestion::Ask(q) if matches!(q.then, Then::WhatDoes | Then::ThereWay) => {
            Some(key_reply(answers))
        }
        // Escape leaves this menu, and nothing picked asks again
        PendingQuestion::Ask(AskQuestion {
            then: Then::Tutorial,
            form: AskForm::Menu { rows, .. },
            ..
        }) => Some(match answers.next().map(String::as_str) {
            None | Some("pick \\e") => Reply::Quit,
            Some(pick) => picked_rows(rows, &mut std::iter::once(&pick.to_string())),
        }),
        PendingQuestion::Ask(q) => ask_reply(&q.form, answers),
        _ => sell_reply(answers),
    }
}

/// The key C read, by the driver's name of it.
// C: cmd.c yn_function
fn key_reply<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    match answers.next().and_then(|a| a.strip_prefix("yn ")) {
        None | Some("\\e") => Reply::Quit,
        Some("\\s") => Reply::Text(" ".into()),
        Some("\\n") => Reply::Text("\n".into()),
        Some("\\\\") => Reply::Text("\\".into()),
        Some(key) => Reply::Text(key.into()),
    }
}

/// C's answer to an offer: `a` is its own reply.
fn sell_reply<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Option<Reply> {
    let mut answers = answers.peekable();
    match answers.peek().map(|a| a.as_str()) {
        Some("yn a") => {
            answers.next();
            Some(Reply::All)
        }
        _ => yes_no_quit(&mut answers),
    }
}

/// The answer to a general question, by how it is put.
fn ask_reply<'a>(form: &AskForm, answers: &mut impl Iterator<Item = &'a String>) -> Option<Reply> {
    match form {
        AskForm::YesNo | AskForm::YesNoQuit | AskForm::YesNoAllQuit => yes_no_quit(answers),
        AskForm::YesNoQuitMenu => {
            let mut answers = answers.peekable();
            if answers.peek().is_some_and(|a| a.as_str() == "yn m") {
                answers.next();
                return Some(Reply::Text("m".into()));
            }
            yes_no_quit(&mut answers)
        }
        AskForm::Line => Some(key_or_line(answers)),
        AskForm::Menu { rows, .. } => Some(picked_rows(rows, answers)),
    }
}

fn asks_ynq(q: &PendingQuestion) -> bool {
    match q {
        PendingQuestion::Lift(_) | PendingQuestion::Lock(_) | PendingQuestion::PayDamage(_) => true,
        PendingQuestion::Music(q) => q.stage != MusicStage::Tune,
        PendingQuestion::Magic(MagicQuestion { ask, .. }) => matches!(ask, MagicAsk::Offer { .. }),
        PendingQuestion::Untrap(q) => !matches!(q.stage, UntrapStage::Tool { .. }),
        _ => false,
    }
}

/// C's answers to a container's menu. A step's are two menus: of the kinds,
/// where only `a`, all of them, is known here, and of the objects, whose
/// letters go by `sortloot`.
// C: pickup.c in_or_out_menu, menu_loot
fn loot_reply<'a>(
    q: &LootQuestion,
    world: &SimulationWorld,
    answers: &mut impl Iterator<Item = &'a String>,
) -> Reply {
    let answer = answers.next().map_or("", String::as_str);
    let words = answer.strip_prefix("pickrow ");
    if let (Some(words), false) = (words, matches!(q.stage, LootStage::Step(_))) {
        let row = q.rows.iter().position(|r| r.text.contains(words));
        return row.map_or(Reply::Quit, |row| Reply::Picks(vec![(row, 0)]));
    }
    let mut keys = answer.strip_prefix("pick ");
    let mut rows: Vec<usize> = (0..q.rows.len()).collect();
    let mut letters: Vec<char> = q.rows.iter().map(|r| r.letter).collect();
    if let LootStage::Step(run) = &q.stage {
        let classes: Vec<_> = q
            .rows
            .iter()
            .map(|r| world.arena.items.get(r.item).map(|i| i.class))
            .collect();
        if classes.iter().any(|c| *c != classes[0]) {
            // the class by its words; the letters behind it name the things
            if keys != Some("a") && words.is_none() {
                return Reply::Quit;
            }
            keys = answers.next().and_then(|a| a.strip_prefix("pick "));
        }
        if run.steps.first() == Some(&LootStep::Out) {
            let items: Vec<ItemId> = q.rows.iter().map(|r| r.item).collect();
            let listed = super::list_keys::listed_order(world, &items);
            let place = |r: &usize| listed.iter().position(|id| *id == items[*r]);
            rows.sort_by_key(place);
            letters = ('a'..='z').take(rows.len()).collect();
        }
    }
    let Some(keys) = keys else {
        return Reply::Quit;
    };
    let chosen = rows
        .iter()
        .zip(&letters)
        .filter(|(_, l)| keys.contains(**l));
    Reply::Picks(chosen.map(|(r, _)| (*r, 0)).collect())
}

/// C's answers to `#tip`. A menu closed as it was opened keeps the row C marks
/// beforehand: the floor, or what she carries.
// C: pickup.c dotip, choose_tip_container_menu, tipcontainer_gettarget
fn tip_reply<'a>(q: &TipQuestion, answers: &mut impl Iterator<Item = &'a String>) -> Reply {
    match &q.stage {
        TipStage::Here(_) => yes_no_quit(answers).unwrap_or(Reply::Quit),
        TipStage::What => {
            let key = answers.next().and_then(|a| a.strip_prefix("yn "));
            let row = q
                .rows
                .iter()
                .position(|r| key == Some(&*r.letter.to_string()));
            row.map_or(Reply::Quit, |row| Reply::Picks(vec![(row, 0)]))
        }
        TipStage::Which(_) | TipStage::Into(_) => {
            let keys = answers.next().and_then(|a| a.strip_prefix("pick "));
            let picked = |r: &QuestionRow| keys.is_some_and(|k| k.contains(r.letter));
            let row = q.rows.iter().position(picked);
            Reply::Picks(row.map(|row| (row, 0)).into_iter().collect())
        }
    }
}

/// C `ynq`'s answer, where `a` is "all": C takes it only where it offers it.
fn yes_no_quit<'a>(answers: &mut impl Iterator<Item = &'a String>) -> Option<Reply> {
    Some(match answers.next().map(String::as_str) {
        Some("yn y" | "yn a") => Reply::Yes,
        Some("yn n") => Reply::No,
        _ => Reply::Quit,
    })
}

/// Where C's lines name the game that is played.
const OUR_NAME: [(&str, &str); 4] = [
    ("welcome to NetHack!", "welcome to Nava!"),
    ("welcome back to NetHack!", "welcome back to Nava!"),
    ("this version of NetHack", "this version of Nava"),
    ("NetHack is filmed", "Nava is filmed"),
];

/// C's line without what its debug mode adds (the kit's C has it, the engine has not):
/// priest.c:649's " (base %ld)" and insight.c:3284's " (%d; hungry %ld; apport %d)". And
/// eat.c:2184's line of an apple on macOS where the engine says UNIX's "Core dumped.".
pub(crate) fn without_debug(msg: &str) -> String {
    // version.c getversionstring: C's program is another one
    if msg.contains(" NetHack Version ") {
        return format!("Nava {}", env!("CARGO_PKG_VERSION"));
    }
    for (c, ours) in OUR_NAME {
        if msg.contains(c) {
            return msg.replace(c, ours);
        }
    }
    if msg == "Delicious!  Must be a Macintosh!" {
        return "Core dumped.".into();
    }
    if let Some((who, rest)) = msg.split_once(", tame (") {
        if let Some((_, rest)) = rest
            .split_once(')')
            .filter(|_| who.starts_with("Status of "))
        {
            return format!("{who}, tame{rest}");
        }
    }
    match msg.split_once(" (base ") {
        Some((line, _)) if msg.ends_with(").") => format!("{line}."),
        _ => msg.to_string(),
    }
}
