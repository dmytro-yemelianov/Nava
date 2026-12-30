//! `new_game`: the character, the options and the pack of a call, to a game under a new id.

use nethacked_agent::{choose_new_game, AgentSession, KeptOptions};
use nethacked_types::Locale;
use rand::RngCore;
use serde_json::{Map, Value};

use super::games::{Game, Games};
use super::store::{new_id, Meta};
use crate::{Turn, Window};

/// The lines of the legend and of the greeting, C's two windows of the start.
struct Opening {
    legend: Vec<String>,
    greeting: Vec<String>,
}

fn locale_of(language: Option<&str>) -> Result<Locale, String> {
    match language {
        None | Some("en") => Ok(Locale::En),
        Some("uk") => Ok(Locale::Uk),
        Some(other) => Err(format!("`language` is `en` or `uk`, not `{other}`.")),
    }
}

impl Games {
    fn character(&self, args: &Map<String, Value>) -> Result<(AgentSession, Opening), String> {
        let text = |name: &str| args.get(name).and_then(Value::as_str);
        let seed = args.get("seed").and_then(Value::as_u64);
        let seed = seed.unwrap_or_else(|| rand::rngs::OsRng.next_u64());
        let locale = locale_of(text("language"))?;
        let field = |name: &str| text(if name == "pettype" { "pet" } else { name });
        let name = text("name").unwrap_or("Hero");
        let choice = choose_new_game(seed, Some(name), field)?;
        let given = args.get("options").and_then(Value::as_array);
        let strings = given.into_iter().flatten().filter_map(Value::as_str);
        let statements: Vec<String> = strings.map(String::from).collect();
        let (start, named) = KeptOptions::default().and(&statements, locale)?;
        let (rules, of) = self.packs.named(text("pack"))?;
        let mut session = AgentSession::new_with_choice_and_options(choice, rules, of, start)?;
        session.set_locale(locale)?;
        session.take_named(named);
        let (legend, greeting) = session.opening();
        Ok((session, Opening { legend, greeting }))
    }

    /// Begins a game and writes it.
    pub(crate) fn begin(&mut self, args: &Map<String, Value>) -> Result<Turn, String> {
        let (mut session, mut opening) = self.character(args)?;
        opening.greeting.extend(self.settle(&mut session));
        let id = new_id();
        let pack = args.get("pack").and_then(Value::as_str);
        let meta = Meta {
            role: session.view().role_name().to_string(),
            pack: pack.map(String::from),
            ..Meta::default()
        };
        let seat = self.seat(&id, session);
        let mut turn = seat.observe();
        let legend = (!opening.legend.is_empty()).then(|| Window {
            after: 0,
            title: String::new(),
            lines: opening.legend,
        });
        turn.put_first(legend.into_iter().collect(), opening.greeting);
        self.insert(&id, Game::new(seat, meta));
        // a game that cannot be written is not begun: a stop would lose it
        if let Err(e) = self.write(&id) {
            self.forget(&id);
            return Err(e);
        }
        Ok(turn)
    }
}
