//! A reply as a client is given it: the map only when it is another than the client has, and
//! of the things only what is new or changed. A recording keeps the whole reply.

use std::collections::BTreeMap;

use serde_json::{json, Value};

/// What the client of a game has of its map and things.
#[derive(Default)]
pub(crate) struct Sent {
    map: Option<Value>,
    things: BTreeMap<(u64, u64), Value>,
}

/// The line of column numbers, above the three characters of a row's number.
fn ruler() -> String {
    let tens = (0..80).step_by(10).map(|x| format!("{x:<10}"));
    format!("   {}", tens.collect::<String>().trim_end())
}

/// The rows that show something, each with its number, under the column numbers.
fn numbered(map: &Value) -> Value {
    let rows = map.as_array().into_iter().flatten().enumerate();
    let rows = rows.filter_map(|(y, row)| {
        let row = row.as_str()?.trim_end();
        (!row.is_empty()).then(|| format!("{y:>2} {row}"))
    });
    json!(std::iter::once(ruler()).chain(rows).collect::<Vec<_>>())
}

fn square(thing: &Value) -> (u64, u64) {
    let number = |name: &str| thing[name].as_u64().unwrap_or_default();
    (number("y"), number("x"))
}

impl Sent {
    /// Rewrites the state of the reply `reply`, the whole of it when `full`, and remembers
    /// what the client now has.
    pub(crate) fn present(&mut self, reply: &mut Value, full: bool) {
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
        if !full {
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
