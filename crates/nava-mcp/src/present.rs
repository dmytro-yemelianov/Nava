//! A reply as a client is given it: the map only when it is another than the client has, and
//! of the things only what is new or changed. A recording keeps the whole reply.

use std::collections::BTreeMap;

use serde_json::{json, Value};

/// What the client of a game has of its map and things.
#[derive(Default)]
pub(crate) struct Sent {
    /// The level the client's things are of.
    level: String,
    map: Option<Value>,
    things: BTreeMap<(u64, u64), Value>,
}

/// The tens and the units of every column, above the three characters of a row's number.
fn ruler() -> [String; 2] {
    let digits = |of: fn(u32) -> u32| {
        let each = (0..80).filter_map(|x| std::char::from_digit(of(x), 10));
        format!("   {}", each.collect::<String>())
    };
    [digits(|x| x / 10), digits(|x| x % 10)]
}

/// The rows that show something, each with its number, under the column numbers.
fn numbered(map: &Value) -> Value {
    let rows = map.as_array().into_iter().flatten().enumerate();
    let rows = rows.filter_map(|(y, row)| {
        let row = row.as_str()?.trim_end();
        (!row.is_empty()).then(|| format!("{y:>2} {row}"))
    });
    json!(ruler().into_iter().chain(rows).collect::<Vec<_>>())
}

fn square(thing: &Value) -> (u64, u64) {
    let number = |name: &str| thing[name].as_u64().unwrap_or_default();
    (number("y"), number("x"))
}

impl Sent {
    /// Rewrites the state of the reply `reply`, the whole of it when `full`, and remembers
    /// what the client now has. The things of another `level` than the client's are all
    /// new, and none of the old are told gone.
    pub(crate) fn present(&mut self, reply: &mut Value, full: bool, level: &str) {
        let Some(state) = reply.get_mut("state").and_then(Value::as_object_mut) else {
            return;
        };
        let map = state.get("map").map(numbered).unwrap_or_default();
        let same = !full && self.map.as_ref() == Some(&map);
        state.insert("map".into(), if same { json!("same") } else { map.clone() });
        self.map = Some(map);
        let all = state
            .get("things")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let now: BTreeMap<_, _> = all.iter().map(|t| (square(t), t.clone())).collect();
        let arrived = self.level != level;
        self.level = level.to_string();
        if !full && !arrived {
            let news = all
                .iter()
                .filter(|t| self.things.get(&square(t)) != Some(*t));
            let news: Vec<Value> = news.cloned().collect();
            let gone = self.things.keys().filter(|at| !now.contains_key(at));
            let gone: Vec<Value> = gone.map(|&(y, x)| json!({ "x": x, "y": y })).collect();
            state.insert("things".into(), json!(news));
            if !gone.is_empty() {
                state.insert("gone".into(), json!(gone));
            }
        }
        self.things = now;
    }
}
