//! A tool's call: the arguments checked, the seat asked, what changed kept.

use serde_json::{json, Map, Value};

use super::games::Games;
use super::tools;
use crate::player::Performed;
use crate::tape::Op;
use crate::{Outcome, Turn};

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

/// The longest reason of a call, in characters.
const WHY_MOST: usize = 500;

/// The reason `why` of a call, unless it is blank.
fn reason(args: &Args) -> Result<Option<String>, String> {
    let why = text(args, "why").trim();
    if why.chars().count() > WHY_MOST {
        return Err(format!("`why` takes at most {WHY_MOST} characters."));
    }
    Ok((!why.is_empty()).then(|| why.to_string()))
}

fn value(turn: &Turn) -> Result<Value, String> {
    serde_json::to_value(turn).map_err(|e| e.to_string())
}

/// The pack's rows with the charges of a wand or a tool under their own name.
fn charged(mut rows: Value) -> Value {
    for row in rows.as_array_mut().into_iter().flatten() {
        // C: objnam.c doname writes charges as `(recharged:charges)`
        let text = row["text"].as_str().unwrap_or_default();
        let number = row["enchantment"].as_i64();
        let charges = number.filter(|n| text.contains(&format!(":{n})")));
        if charges.is_some() {
            row["enchantment"] = Value::Null;
        }
        row["charges"] = json!(charges);
    }
    rows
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
            "new_game" => {
                let turn = self.begin(args)?;
                self.reply(&turn, true)
            }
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
            "branch_game" => {
                let turn = args.get("turn").and_then(Value::as_u64).unwrap_or_default();
                let turn = self.branch(text(args, "game"), turn)?;
                self.reply(&turn, true)
            }
            "list_games" => Ok(self.list()),
            "stage" => self.stage(args),
            "inspect_tile" => self.inspect_tile(args),
            _ => Err(format!("Unknown tool: {name}")),
        }
    }

    /// The reply of `turn` as its client is given it, the whole state when `full`.
    fn reply(&mut self, turn: &Turn, full: bool) -> Result<Value, String> {
        let mut reply = value(turn)?;
        let sent = self.sent.entry(turn.game.clone()).or_default();
        sent.present(&mut reply, full, &turn.level);
        // a game that is closed is sent whole when it is opened again
        if turn.outcome == Outcome::Saved {
            self.sent.remove(&turn.game);
        }
        Ok(reply)
    }

    fn play(&mut self, name: &str, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        let why = reason(args)?;
        let op = match name {
            "command" => {
                let count = args.get("count").and_then(Value::as_u64);
                Op::Command {
                    name: text(args, "command").to_string(),
                    count: count.map(|n| u32::try_from(n).unwrap_or(u32::MAX)),
                    menu: args
                        .get("menu")
                        .and_then(Value::as_bool)
                        .unwrap_or_default(),
                    answers: answers(args),
                }
            }
            _ => Op::Answer {
                answers: answers(args),
            },
        };
        let (done, warning) = self.act(id, op, why)?;
        let Performed::Turn(mut turn) = done else {
            return Err("the game gave no turn".into());
        };
        turn.messages.extend(warning);
        self.after_play(id, &mut turn)?;
        self.reply(&turn, false)
    }

    fn observe(&mut self, id: &str) -> Result<Value, String> {
        let game = self.get(id)?;
        let level = game.seat.session_mut().view().level_key();
        let mut reply = match game.meta.last.clone() {
            Some(last) => last,
            None => {
                let mut turn = game.seat.observe();
                turn.put_first(Vec::new(), std::mem::take(&mut game.greeting));
                value(&turn)?
            }
        };
        let sent = self.sent.entry(id.to_string()).or_default();
        sent.present(&mut reply, true, &level);
        Ok(reply)
    }

    fn look_at(&mut self, args: &Args) -> Result<Value, String> {
        let (id, (x, y)) = (text(args, "game"), square(args));
        let what = self.get(id)?.seat.look_at(x, y);
        let what = what.ok_or("No such square: x is 0 to 79, y is 0 to 20.")?;
        Ok(json!({ "game": id, "x": x, "y": y, "what": what }))
    }

    fn inventory(&mut self, id: &str) -> Result<Value, String> {
        let rows = self.get(id)?.seat.inventory();
        Ok(json!({ "game": id, "rows": charged(without(rows, "index")) }))
    }

    fn discoveries(&mut self, id: &str) -> Result<Value, String> {
        let (done, _) = self.act(id, Op::Discoveries, None)?;
        let Performed::Other(rows) = done else {
            return Err("the game gave no rows".into());
        };
        // to see the list is to have seen what is in it
        self.write(id)?;
        Ok(json!({ "game": id, "rows": without(rows?, "number") }))
    }

    fn set_option(&mut self, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        if self.get(id)?.meta.over {
            return Err(OVER.into());
        }
        let option = text(args, "option").to_string();
        let (done, warning) = self.act(id, Op::Option { option }, None)?;
        let Performed::Other(set) = done else {
            return Err("the option was not set".into());
        };
        let set = set?;
        let mut said: Vec<Value> = set["messages"].as_array().cloned().unwrap_or_default();
        if set["accepted"] != true {
            // C refuses some without a word, such as one of the start in play
            let said: Vec<&str> = said.iter().filter_map(Value::as_str).collect();
            return Err(match said.is_empty() {
                true => "The game does not take this option now.".into(),
                false => said.join("\n"),
            });
        }
        self.write(id)?;
        said.extend(warning.map(Value::from));
        Ok(json!({ "game": id, "messages": said }))
    }

    fn list(&mut self) -> Value {
        let games = self.store.list();
        let games = games.into_iter().map(|(id, filed)| {
            let meta = self.current(&id).or(filed);
            match meta {
                Some(m) => {
                    let mut line = json!({
                        "game": id, "name": m.name, "role": m.role, "turn": m.turn,
                        "place": m.place, "pack": m.pack, "over": m.over,
                    });
                    if let Some(of) = m.branch {
                        line["branch"] = json!(of);
                    }
                    line
                }
                None => json!({ "game": id, "broken": true }),
            }
        });
        json!({ "games": games.collect::<Vec<_>>() })
    }

    fn stage(&mut self, args: &Args) -> Result<Value, String> {
        let id = text(args, "game");
        let scene = args.get("stage").map(Value::to_string).unwrap_or_default();
        let (done, warning) = self.act(id, Op::Stage { scene }, None)?;
        let mut turn = match done {
            Performed::Turn(turn) => turn,
            Performed::Other(refused) => return Err(refused.err().unwrap_or_default()),
        };
        turn.messages.extend(warning);
        self.write(id)?;
        self.reply(&turn, false)
    }

    fn inspect_tile(&mut self, args: &Args) -> Result<Value, String> {
        let (id, (x, y)) = (text(args, "game"), square(args));
        let tile = self.get(id)?.session().inspect_tile(x, y)?;
        Ok(json!({ "game": id, "tile": tile }))
    }
}
