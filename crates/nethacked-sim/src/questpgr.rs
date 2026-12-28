//! The quest pager (C questpgr.c): the texts of `quest.lua`, read by a Lua state of their own,
//! and the arrival message of a special level; what the hero is told on the quest's levels
//! (quest.c `onquest`).

mod convert;
mod onquest;
#[cfg(test)]
mod tests;
mod uk;
#[cfg(test)]
mod uk_tests;

use nethacked_lua::Value;
use nethacked_types::{Coord, BUFSZ};

use crate::events::GameEvent;
use crate::splev::lua::args::{get_table_option, get_table_str_opt};
use crate::splev::lua::{LoadError, State};
use crate::world::{say, SimulationWorld};

/// C `QTEXT_FILE`.
const QTEXT_FILE: &str = "quest.lua";

/// A text of `quest.lua`, whether C shows it in a window, and the line that `^P` recalls.
struct QuestText {
    text: String,
    window: bool,
    synopsis: Option<String>,
    /// Whether the synopsis is made up of the text.
    made: bool,
    /// The section, id and line of an array where the text was found.
    found: (String, String, Option<usize>),
}

/// The line that stands for a long text without one of its own.
// C: part of questpgr.c com_pager_core
fn made_synopsis(text: &str) -> String {
    let cut: String = text.chars().take(BUFSZ - 1 - 2).collect();
    format!("[{}]", cut.replace('\n', " "))
}

/// The text as C puts it: a text of several lines or a very long one goes to a window by
/// default, and gets a line for `^P` made of it.
// C: questpgr.c com_pager_core
fn put(
    text: String,
    synopsis: Option<String>,
    how: &str,
    (section, id): (String, String),
    number: Option<usize>,
) -> Option<QuestText> {
    let long = text.contains('\n') || text.len() >= BUFSZ - 1;
    let window = match how {
        "pline" => false,
        "default" => long,
        _ => true,
    };
    let made = how == "default" && long && synopsis.is_none();
    let synopsis = synopsis.or_else(|| made.then(|| made_synopsis(&text)));
    Some(QuestText {
        text,
        window,
        synopsis,
        made,
        found: (section, id, number),
    })
}

impl SimulationWorld {
    /// C `com_pager(msgid)`: a text for every role.
    // C: questpgr.c com_pager
    pub(crate) fn com_pager(&mut self, msgid: &str, events: &mut Vec<GameEvent>) {
        self.com_pager_core("common", msgid, None, events);
    }

    /// C `qt_pager(msgid)`: her role's text, else the one for every role.
    // C: questpgr.c qt_pager
    pub(crate) fn qt_pager(&mut self, msgid: &str, events: &mut Vec<GameEvent>) {
        let filecode = self.filecode();
        if !self.com_pager_core(&filecode, msgid, None, events) {
            self.com_pager(msgid, events);
        }
    }

    /// C `stinky_nemesis(mon)`: the words for the nemesis who died tell of noxious fumes.
    // C: questpgr.c stinky_nemesis
    fn stinky_nemesis(&mut self) -> bool {
        let filecode = self.filecode();
        let Some(mesg) = self.pager_text(&filecode, "killed_nemesis", None) else {
            return false;
        };
        let mesg = mesg.text.replace('\n', " ").to_lowercase();
        let bad = ["noxious", "poisonous", "toxic"];
        let after = bad.iter().find_map(|word| mesg.find(word));
        after.is_some_and(|i| mesg[i..].contains(" gas") || mesg[i..].contains(" fumes"))
    }

    /// C `nemesis_stinks(mx, my)`, when the nemesis is one who does: the cloud
    /// of gas is not the hero's, even if she killed it.
    // C: quest.c nemesis_stinks
    pub(crate) fn nemesis_stinks(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        if self.stinky_nemesis() {
            let save_mon_moving = std::mem::replace(&mut self.attack.mon_moving, true);
            self.create_gas_cloud(at, 5, 8, events);
            self.attack.mon_moving = save_mon_moving;
        }
    }

    /// C `gu.urole.filecode`: "Arc" of "Archeologist".
    pub(crate) fn filecode(&self) -> String {
        self.role_name().chars().take(3).collect()
    }

    /// C `com_pager_core(section, msgid, showerror, rawtext)`: the text `msgid`
    /// of `section` in `quest.lua`, or in the text `source` of a test. False when
    /// there is none.
    // C: questpgr.c com_pager_core
    fn com_pager_core(
        &mut self,
        section: &str,
        msgid: &str,
        source: Option<&str>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let Some(told) = self.pager_text(section, msgid, source) else {
            return false;
        };
        // how it is put and whether `^P` gets a line are the English text's
        let said = self.said(&told);
        match told.window {
            true => self.deliver_by_window(&said.text, said.uk, events),
            false => self.deliver_by_pline(&said.text, said.uk, events),
        }
        if let Some((synopsis, uk)) = &said.synopsis {
            let text = self.convert_in(synopsis, *uk);
            events.push(GameEvent::MsgHistory { text });
        }
        true
    }

    /// The text of `com_pager_core`, not told (C `rawtext`).
    // C: questpgr.c com_pager_core
    fn pager_text(
        &mut self,
        section: &str,
        msgid: &str,
        source: Option<&str>,
    ) -> Option<QuestText> {
        // C keeps the state of the first text, whose `nhlib.lua` draws; the engine reads the
        // file anew, which gives the same texts
        let mut lua = match self.marks.questlua {
            true => self.new_state(),
            false => self.nhl_init(),
        }
        .ok()?;
        let read = match source {
            Some(text) => {
                let run = lua.exec(self, QTEXT_FILE, text.as_bytes());
                run.map(drop).map_err(LoadError::from)
            }
            None => self.nhl_loadlua(&mut lua, QTEXT_FILE),
        };
        let text = match read {
            Ok(()) => {
                self.marks.questlua = true;
                self.quest_text(&mut lua, section, msgid).unwrap_or(None)
            }
            Err(_) => None,
        };
        self.nhl_done(lua);
        text
    }

    /// `questtext[section][msgid]` of the state, or the text its `msg_fallbacks` names: its
    /// `text`, or one of the array's by `rn2(nelems) + 1`.
    // C: questpgr.c com_pager_core
    fn quest_text(
        &mut self,
        lua: &mut State,
        section: &str,
        msgid: &str,
    ) -> Result<Option<QuestText>, LoadError> {
        let questtext = lua.global("questtext");
        let texts = lua.get(&questtext, &Value::str(section));
        let mut found = lua.get(&texts, &Value::str(msgid));
        let mut other = None;
        if !matches!(found, Value::Table(_)) && matches!(texts, Value::Table(_)) {
            let fallbacks = lua.get(&questtext, &Value::str("msg_fallbacks"));
            if let Some(fallback) = get_table_str_opt(lua, self, &[fallbacks], msgid, None)? {
                found = lua.get(&texts, &Value::str(fallback.clone()));
                other = Some(fallback);
            }
        }
        if !matches!(found, Value::Table(_)) {
            return Ok(None);
        }
        let id = other.unwrap_or_else(|| msgid.to_owned());
        let entry = [found];
        let text = get_table_str_opt(lua, self, &entry, "text", None)?;
        let synopsis = get_table_str_opt(lua, self, &entry, "synopsis", None)?;
        let howtoput = ["pline", "window", "text", "menu", "default"];
        let output = get_table_option(lua, &entry, "output", Some("default"), &howtoput)?;
        // a text of several lines or a very long one goes to a window by default
        let found = (section.to_owned(), id);
        let told = |text, number| put(text, synopsis, howtoput[output], found, number);
        if let Some(text) = text {
            return Ok(told(text, None));
        }
        let nelems = lua.len(&entry[0]);
        if nelems < 2 {
            return Ok(None);
        }
        let n = i64::from(self.rn2(nelems as u32)) + 1;
        let line = lua.get(&entry[0], &Value::Int(n));
        let line = lua.check_str(Some(&line), -1)?;
        let line = String::from_utf8_lossy(&line).into_owned();
        Ok(told(line, Some(n as usize)))
    }

    /// C `deliver_by_pline(str)`: each line of `text`, converted.
    // C: questpgr.c deliver_by_pline
    fn deliver_by_pline(&self, text: &str, uk: bool, events: &mut Vec<GameEvent>) {
        let mut rest = text;
        while !rest.is_empty() {
            let (line, next) = rest.split_once('\n').unwrap_or((rest, ""));
            let line = self.convert_in(line, uk);
            if !line.is_empty() {
                say(events, &line); // C pline says nothing of an empty line
            }
            rest = next;
        }
    }

    /// C `deliver_by_window(msg, how)`: the converted lines on a page, the
    /// empty ones too.
    // C: questpgr.c deliver_by_window
    fn deliver_by_window(&self, msg: &str, uk: bool, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Page {
            title: String::new(),
            lines: self.page_lines(msg, uk),
        });
    }

    /// The converted lines of a page.
    fn page_lines(&self, msg: &str, uk: bool) -> Vec<String> {
        let msg = msg.strip_suffix('\n').unwrap_or(msg);
        let lines = msg.split('\n').map(|line| self.convert_in(line, uk));
        lines.collect()
    }

    /// C `deliver_splev_message()`: what the level's file had to say, once.
    // C: questpgr.c deliver_splev_message
    pub fn deliver_splev_message(&mut self, events: &mut Vec<GameEvent>) {
        if let Some(text) = self.lev_message.take() {
            for line in text.lines() {
                let (line, uk) = self.arrival_line(line);
                self.deliver_by_pline(line, uk, events);
            }
        }
    }
}
