//! The trace itself (format in `tests/oracle/README.md`) and its parser.

use std::collections::BTreeMap;

use nethacked_i18n::monnam::display::{Helper, Word};

use super::{words, Draw};

/// A parsed trace: `# key: value` header (the `end-` keys go to `end`, with
/// the prefix removed) and the body in C's order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    pub header: BTreeMap<String, String>,
    /// The state after the last recorded command, keyed like `header`.
    pub end: BTreeMap<String, String>,
    pub events: Vec<TraceEvent>,
}

/// One body line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEvent {
    Rng(Draw),
    Msg(String),
    Ask(String),
    Menu(String),
    File(String),    // `file NAME`: a text of the playground that C shows
    History(String), // `history TEXT`: C putmsghistory
    Win(String),
    /// `key o`, `yn l`, `ext quit`, `line ...`.
    Cmd(String),
    /// `step <name> ident=<n>`: C is about to run this step of `newgame`
    /// (`init_objects`, `role_init`, ...); `ident` is the id counter then.
    Step {
        name: String,
        ident: u64,
    },
    /// `draws <n>`: after a `step` the trace does not keep, the number of
    /// core RNG draws C made in it.
    Draws(u64),
    /// `probe <text>`: a line the kit's Lua printed (a type's look and
    /// knowledge, a pack object's fields); `key=value` pairs.
    Probe(String),
    /// A state line of the monster oracle (O5): `level sq mon mongone hero
    /// vitals call poss ret seen achieved`. `tag` is the first word, `text` the rest,
    /// untouched; the loader (X3) gives each tag its types.
    State {
        tag: String,
        text: String,
    },
    /// `word <helper> "<result>"`: an imagined word C's helper returned.
    Word(Helper, Word),
}

/// The tags of [`TraceEvent::State`].
pub const STATE_TAGS: [&str; 12] = [
    "level", "sq", "mon", "mongone", "hero", "vitals", "call", "poss", "ret", "seen", "achieved",
    "known",
];

/// Reads `tests/oracle/traces/<name>.trace` from the workspace root.
///
/// # Panics
///
/// Panics if the file is missing or a line does not parse.
pub fn load(name: &str) -> Trace {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/oracle/traces");
    let path = format!("{dir}/{name}.trace");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Parses a trace; the error names the first bad line.
pub fn parse(text: &str) -> Result<Trace, String> {
    let mut t = Trace::default();
    for (n, line) in text.lines().enumerate() {
        parse_line(&mut t, line).map_err(|e| format!("line {}: {e}: {line:?}", n + 1))?;
    }
    Ok(t)
}

fn parse_line(t: &mut Trace, line: &str) -> Result<(), String> {
    if let Some(h) = line.strip_prefix("# ") {
        let (k, v) = h.split_once(':').ok_or("header without ':'")?;
        let v = v.trim().to_string();
        match k.strip_prefix("end-") {
            Some(k) => t.end.insert(k.to_string(), v),
            None => t.header.insert(k.to_string(), v),
        };
        return Ok(());
    }
    let (tag, text) = line.split_once(' ').unwrap_or((line, ""));
    let text = text.to_string();
    let event = match tag {
        "rng" => TraceEvent::Rng(parse_draw(&text).ok_or("bad rng line")?),
        "msg" => TraceEvent::Msg(text),
        "ask" => TraceEvent::Ask(text),
        "menu" => TraceEvent::Menu(text),
        "win" => TraceEvent::Win(text),
        "cmd" => TraceEvent::Cmd(text),
        "step" => parse_step(&text).ok_or("bad step line")?,
        "draws" => TraceEvent::Draws(text.parse().map_err(|_| "bad draws line")?),
        "probe" => TraceEvent::Probe(text),
        "word" => {
            let (helper, word) = words::parse_word(&text).ok_or("bad word line")?;
            TraceEvent::Word(helper, word)
        }
        t if STATE_TAGS.contains(&t) => TraceEvent::State {
            tag: t.to_string(),
            text,
        },
        "file" => TraceEvent::File(text),
        "history" => TraceEvent::History(text),
        _ => return Err("unknown line".into()),
    };
    t.events.push(event);
    Ok(())
}

/// `<name> ident=<n>`.
fn parse_step(s: &str) -> Option<TraceEvent> {
    let (name, ident) = s.split_once(" ident=")?;
    Some(TraceEvent::Step {
        name: name.to_string(),
        ident: ident.parse().ok()?,
    })
}

/// The `step` marks of `newgame`, in order, as `(name, ident)`.
pub fn steps(t: &Trace) -> Vec<(String, u64)> {
    let step = |e: &TraceEvent| match e {
        TraceEvent::Step { name, ident } => Some((name.clone(), *ident)),
        _ => None,
    };
    t.events.iter().filter_map(step).collect()
}

/// The `probe` lines, in order, without the tag.
pub fn probes(t: &Trace) -> Vec<String> {
    let probe = |e: &TraceEvent| match e {
        TraceEvent::Probe(p) => Some(p.clone()),
        _ => None,
    };
    t.events.iter().filter_map(probe).collect()
}

/// The value of `key` in a `probe` line's `key=value` pairs (a value in
/// double quotes may hold spaces; the quotes are dropped).
pub fn probe_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = line.find(&format!(" {key}="))? + key.len() + 2;
    let rest = &line[at..];
    match rest.strip_prefix('"') {
        Some(q) => q.split_once('"').map(|(v, _)| v),
        None => Some(rest.split(' ').next().unwrap_or("")),
    }
}

/// One draw of a `rng` line, without the tag.
pub fn parse_draw(s: &str) -> Option<Draw> {
    let (call, site) = s.split_once(" @")?;
    let (call, result) = call.rsplit_once('=')?;
    let (func, args) = call.strip_suffix(')')?.split_once('(')?;
    let args = args.split(',').map(|a| a.trim().parse().ok());
    // rn2 called through a pointer (rumors.c get_rnd_text) is logged by the raw draw's name
    let func = if func == "RND" { "rn2" } else { func };
    Some(Draw {
        func: func.to_string(),
        args: args.collect::<Option<Vec<i64>>>()?,
        result: result.parse().ok()?,
        site: site.to_string(),
    })
}

/// The `msg` lines, in order.
pub fn messages(t: &Trace) -> Vec<String> {
    let msg = |e: &TraceEvent| match e {
        TraceEvent::Msg(m) => Some(m.clone()),
        _ => None,
    };
    t.events.iter().filter_map(msg).collect()
}

/// The `rng` lines, in order.
pub fn draws(t: &Trace) -> Vec<Draw> {
    let draw = |e: &TraceEvent| match e {
        TraceEvent::Rng(d) => Some(d.clone()),
        _ => None,
    };
    t.events.iter().filter_map(draw).collect()
}
