//! A tool's call: the arguments checked, the seat asked, what changed kept.

use serde_json::{json, Map, Value};

use super::games::Games;
use super::tools;
use crate::Turn;

const OVER: &str = "The game is over.";

type Args = Map<String, Value>;

fn text<'a>(args: &'a Args, name: &str) -> &'a str {
    args.get(name).and_then(Value::as_str).unwrap_or_default()
}

/// The answers of a call: a text, or `None` for Escape.
fn answers(args: &Args) -> Vec<Option<String>> {
    let given = args.get("answers").and_then(Value::as_array);
    let each = given.into_iter().flatten();
    each.map(|a| a.as_str().map(String::from)).collect()
}

fn value(turn: &Turn) -> Result<Value, String> {
    serde_json::to_value(turn).map_err(|e| e.to_string())
}

/// The square `x`, `y` of a call.
fn square(args: &Args) -> (usize, usize) {
    let number = |name| args.get(name).and_then(Value::as_u64).unwrap_or_default();
    let of = |name| usize::try_from(number(name)).unwrap_or(usize::MAX);
    (of("x"), of("y"))
}

/// The rows of a list without the field `hidden`, which the game keeps for itself.
fn without(rows: impl serde::Serialize, hidden: &str) -> Value {
    let mut rows = json!(rows);
    for row in rows.as_array_mut().into_iter().flatten() {
        if let Some(row) = row.as_object_mut() {
            row.remove(hidden);
        }
    }
    rows
}

impl Games {
    /// Runs the tool `name`, which the list of the server has. `Ok` is its structured
    /// result; `Err` says what to do.
    pub(crate) fn call(&mut self, name: &str, args: &Args) -> Result<Value, String> {
        tools::check(name, args)?;
        match name {
            "new_game" => value(&self.begin(args)?),
            "command" | "answer" => self.play(name, args),
            "observe" => self.observe(text(args, "game")),
            "look_at" => self.look_at(args),
            "inventory" => self.inventory(text(args, "game")),
            "discoveries" => self.discoveries(text(args, "game")),
            "messages" => {
                let id = text(args, "game");
                let lines = self.get(id)?.seat.messages();
                Ok(json!({ "game": id, "messages": lines }))
            }
            "set_option" => self.set_option(args),
            "list_games" => Ok(self.list()),
            "stage" => self.stage(args),
            "inspect_tile" => self.inspect_tile(args),
            _ => Err(format!("Unknown tool: {name}")),
        }
    }

    fn play(&mut self, name: &str, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        self.get(id)?;
        self.before_play(id);
        let seat = &mut self.get(id)?.seat;
        let mut turn = match name {
            "command" => {
                let count = args.get("count").and_then(Value::as_u64);
                let count = count.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
                let menu = args.get("menu").and_then(Value::as_bool);
                let command = text(args, "command");
                seat.command(command, count, menu.unwrap_or(false), &answers(args))
            }
            _ => seat.answer(&answers(args)),
        };
        self.after_play(id, &mut turn)?;
        value(&turn)
    }

    fn observe(&mut self, id: &str) -> Result<Value, String> {
        let game = self.get(id)?;
        if let Some(last) = game.meta.last.clone() {
            return Ok(last);
        }
        let mut turn = game.seat.observe();
        turn.put_first(Vec::new(), std::mem::take(&mut game.greeting));
        value(&turn)
    }

    fn look_at(&mut self, args: &Args) -> Result<Value, String> {
        let (id, (x, y)) = (text(args, "game"), square(args));
        let what = self.get(id)?.seat.look_at(x, y);
        let what = what.ok_or("No such square: x is 0 to 79, y is 0 to 20.")?;
        Ok(json!({ "game": id, "x": x, "y": y, "what": what }))
    }

    fn inventory(&mut self, id: &str) -> Result<Value, String> {
        let rows = self.get(id)?.seat.inventory();
        Ok(json!({ "game": id, "rows": without(rows, "index") }))
    }

    fn discoveries(&mut self, id: &str) -> Result<Value, String> {
        let rows = self.get(id)?.seat.discoveries();
        // to see the list is to have seen what is in it
        self.write(id)?;
        Ok(json!({ "game": id, "rows": without(rows, "number") }))
    }

    fn set_option(&mut self, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        let game = self.get(id)?;
        if game.meta.over {
            return Err(OVER.into());
        }
        let outcome = game.session().set_named_option(text(args, "option"));
        if !outcome.accepted {
            // C refuses some without a word, such as one of the start in play
            return Err(match outcome.messages.is_empty() {
                true => "The game does not take this option now.".into(),
                false => outcome.messages.join("\n"),
            });
        }
        self.write(id)?;
        Ok(json!({ "game": id, "messages": outcome.messages }))
    }

    fn list(&mut self) -> Value {
        let games = self.store.list();
        let games = games.into_iter().map(|(id, filed)| {
            let meta = self.current(&id).or(filed);
            match meta {
                Some(m) => json!({
                    "game": id, "name": m.name, "role": m.role, "turn": m.turn,
                    "place": m.place, "pack": m.pack, "over": m.over,
                }),
                None => json!({ "game": id, "broken": true }),
            }
        });
        json!({ "games": games.collect::<Vec<_>>() })
    }

    fn stage(&mut self, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        let scene = args.get("stage").map(Value::to_string).unwrap_or_default();
        let game = self.get(id)?;
        game.session().stage(&scene)?;
        game.seat.ask_again();
        let turn = game.seat.observe();
        self.write(id)?;
        value(&turn)
    }

    fn inspect_tile(&mut self, args: &Args) -> Result<Value, String> {
        let (id, (x, y)) = (text(args, "game"), square(args));
        let tile = self.get(id)?.session().inspect_tile(x, y)?;
        Ok(json!({ "game": id, "tile": tile }))
    }
}
