//! What a host keeps between games, C's files: the bones and the record of scores. The
//! engine opens no file and neither goes into the save, so the host gives them to each new
//! or loaded game and takes back what changed.

use std::collections::BTreeMap;

use nethacked_data::ruleset::RulesetRef;
use nethacked_sim::GameEvent;
use nethacked_types::Locale;

use crate::session::AgentSession;
use crate::topten::{parse_record, prscore, record_text};

/// A bones file the host is to keep, or with no file to delete. `header` is the first
/// line of the file made, or of the one taken: the host deletes no other.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BonesChange {
    pub bonesid: String,
    pub file: Option<String>,
    pub header: String,
}

/// The host's files as an API gives them to a game and gets them back: the bones by
/// `bonesid`, and the record's text. What is left out of a gift stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostFiles {
    pub bones: BTreeMap<String, String>,
    pub record: Option<String>,
    /// C's `xlogfile`: a line of each game ended, to append to what the host keeps.
    pub xlog: Option<String>,
}

fn ruleset_name(ruleset: &RulesetRef) -> String {
    let plain = |c: char| match c.is_ascii_alphanumeric() || c == '-' {
        true => c,
        false => '_',
    };
    let name = format!("{}-{}", ruleset.id, ruleset.hash);
    name.chars().map(plain).collect()
}

/// The name in the host's key or folder for the scores of `ruleset`, as that of its bones:
/// two rulesets share no record. None for the original's, whose record, `xlogfile` and end
/// files are where they always were.
pub fn scores_ruleset(ruleset: &RulesetRef) -> Option<String> {
    let original = RulesetRef::vanilla();
    let same = ruleset.id == original.id && ruleset.hash == original.hash;
    (!same).then(|| ruleset_name(ruleset))
}

/// The first line of a bones file, its header: it has the checksum of the rest.
fn header(file: &str) -> String {
    file.split('\n').next().unwrap_or_default().into()
}

impl AgentSession {
    /// Gives the game a bones file the host keeps under `bonesid`.
    pub fn give_bones(&mut self, bonesid: &str, file: &str) {
        self.bones_held.insert(bonesid.into(), header(file));
        self.world_mut().give_bones(bonesid, file);
    }

    /// The ruleset's name in the host's key or folder for its bones: two rulesets share
    /// no bones. It has no `.` and no path, and no version: C's check of an older build's
    /// file is the header's.
    pub fn bones_ruleset(&self) -> String {
        ruleset_name(&self.world().ruleset_ref)
    }

    /// [`scores_ruleset`] of this game's rules.
    pub fn scores_ruleset(&self) -> Option<String> {
        scores_ruleset(&self.world().ruleset_ref)
    }

    /// The `bonesid`s of the files the game was given or gave.
    pub fn held_bones(&self) -> Vec<String> {
        self.bones_held.keys().cloned().collect()
    }

    /// Whether the game has the file of `bonesid` whose first line is `first`: then the
    /// host need not read the rest.
    pub fn holds_bones(&self, bonesid: &str, first: &str) -> bool {
        self.bones_held.get(bonesid).is_some_and(|h| h == first)
    }

    /// Brings one level's bones of a running game to what the host has now, as C opens the
    /// file when the level is made: with no `file` another game took them, and a file
    /// with another first line is given.
    // C: bones.c getbones
    pub fn sync_bones(&mut self, bonesid: &str, file: Option<&str>) {
        match file {
            Some(file) if self.holds_bones(bonesid, &header(file)) => {}
            Some(file) => self.give_bones(bonesid, file),
            None => {
                self.world_mut().take_bones(bonesid, &mut Vec::new());
                self.bones_held.remove(bonesid);
            }
        }
    }

    /// The files to keep and to delete since the last call, by the games' events
    /// `BonesMade` and `BonesTaken`: read from the store, so none is missed in a command
    /// of many steps.
    pub fn bones_changes(&mut self) -> Vec<BonesChange> {
        let now: BTreeMap<&str, &str> = self.world().bones_files().collect();
        let gone = self.bones_held.iter();
        let gone = gone.filter(|(id, _)| !now.contains_key(id.as_str()));
        let mut changes: Vec<BonesChange> = gone
            .map(|(id, header)| BonesChange {
                bonesid: id.clone(),
                file: None,
                header: header.clone(),
            })
            .collect();
        for (id, file) in &now {
            if self.bones_held.get(*id) != Some(&header(file)) {
                changes.push(BonesChange {
                    bonesid: (*id).into(),
                    file: Some((*file).into()),
                    header: header(file),
                });
            }
        }
        let held = now.iter().map(|(id, f)| ((*id).into(), header(f)));
        self.bones_held = held.collect();
        changes
    }

    /// Gives the game the record of scores, the text of C's `record` file.
    pub fn give_record(&mut self, record: &str) {
        self.world_mut().set_scores(parse_record(record));
    }

    /// [`Self::give_bones`] for each file of `files`, and [`Self::give_record`] for its
    /// record.
    pub fn give_files(&mut self, files: &HostFiles) {
        for (bonesid, file) in &files.bones {
            self.give_bones(bonesid, file);
        }
        if let Some(record) = &files.record {
            self.give_record(record);
        }
        if let Some(xlog) = &files.xlog {
            self.give_xlog(xlog);
        }
    }

    /// Gives the game the `xlogfile` the host keeps: what it writes is added to it.
    pub fn give_xlog(&mut self, xlog: &str) {
        self.xlog = xlog.into();
    }

    /// The `xlogfile`: what the host gave, and a line for each game that ended here.
    // C: topten.c writexlentry
    pub fn xlog(&mut self) -> String {
        self.finish_unasked();
        self.xlog.clone()
    }

    /// Keeps the lines that the step's events write.
    pub(crate) fn keep_xlog(&mut self) {
        for event in &self.last_events {
            if let GameEvent::GameEnded { xlog } = event {
                self.xlog.push_str(xlog);
            }
        }
    }

    /// The last line of the `xlogfile`, with its newline.
    pub(crate) fn xlog_line(&self) -> String {
        let last = self.xlog.split_inclusive('\n').next_back();
        last.unwrap_or_default().into()
    }

    /// The files to keep for the next game: [`Self::bones`] and [`Self::record`].
    pub fn files(&mut self) -> HostFiles {
        HostFiles {
            bones: self.bones(),
            record: Some(self.record()),
            xlog: Some(self.xlog()),
        }
    }

    /// Every bones file the game holds, by `bonesid`, for a host that asks nothing at
    /// an end: the end is finished first.
    pub fn bones(&mut self) -> BTreeMap<String, String> {
        self.finish_unasked();
        let files = self.world().bones_files();
        files.map(|(id, f)| (id.into(), f.into())).collect()
    }

    /// The record's text, with this game's line once it has ended.
    pub fn record(&mut self) -> String {
        self.finish_unasked();
        record_text(self.world().scores())
    }

    /// The second half of an end for a host that asks no question of the disclosure, as
    /// with `disclose:none`: the score and the bones come of it.
    fn finish_unasked(&mut self) {
        let events = self.world_mut().finish_end(false);
        if !events.is_empty() {
            self.set_last_events(events);
        }
    }
}

/// The list of every score of `record`, as C's `nethack -s all` shows it: what a start
/// screen opens. Without an entry, C's line of that alone.
// C: topten.c prscore
pub fn score_list(record: &str, locale: Locale) -> Vec<String> {
    let list = parse_record(record);
    let mut lines = prscore(&list, &["all".into()], "nethacked", locale);
    if list.is_empty() {
        lines.truncate(2); // the usage of the command line is not for a screen
    }
    lines
}

/// The lines of `nethack -s` with the arguments `args` that follow it, of the entries of
/// `record`; without a name among them, those of `name`.
// C: topten.c prscore
pub fn scores_asked(record: &str, args: &[String], name: &str, locale: Locale) -> Vec<String> {
    let mut args = args.to_vec();
    // decided: C takes the user's number when PERS_IS_UID: the record keeps no number
    if args.iter().all(|a| a == "-v") {
        args.push(name.into());
    }
    prscore(&parse_record(record), &args, "nethacked", locale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Command, Reply};

    /// A game given nothing but a bones file and a record tells the host what became of
    /// them, and keeps quiet the next time.
    #[test]
    fn what_the_host_gave_is_not_told_back_and_what_is_taken_is() {
        let mut s = AgentSession::new(3).unwrap();
        s.give_bones("D0.3", "head\nbody");
        assert_eq!(s.bones_changes(), []);
        assert!(s.world_mut().take_bones("D0.3", &mut Vec::new()));
        let taken = BonesChange {
            bonesid: "D0.3".into(),
            file: None,
            header: "head".into(),
        };
        assert_eq!(s.bones_changes(), [taken]);
        assert_eq!(s.bones_changes(), []);
    }

    /// A host that asks nothing gets the score of an end.
    #[test]
    fn an_end_nobody_is_asked_about_leaves_its_line() {
        let mut s = AgentSession::new(3).unwrap();
        s.start_clock(1_800_000_000);
        s.give_record("");
        assert_eq!(s.record(), "");
        // a game of no points is not recorded (C topten): she has gold
        s.set_dev(true);
        s.stage(r#"{"items":[{"name":"gold piece","qty":500}]}"#)
            .unwrap();
        let quit = s.command(Command::Quit, &[Answer::YesNo('y')]);
        assert!(matches!(quit, Reply::Done { .. }));
        let record = s.record();
        assert_eq!(parse_record(&record).len(), 1, "{record}");
        assert_eq!(s.record(), record);
        // the extended log beside it: the line of the end, once
        let files = s.files();
        let xlog = files.xlog.unwrap();
        assert_eq!(xlog.lines().count(), 1, "{xlog}");
        assert!(xlog.contains("\tdeath=quit"), "{xlog}");
        let mut next = AgentSession::new(4).unwrap();
        next.give_files(&HostFiles {
            xlog: Some(xlog.clone()),
            ..Default::default()
        });
        assert_eq!(next.xlog(), xlog);
        let list = score_list(&record, Locale::En);
        assert!(list.iter().any(|l| l.contains("quit")), "{list:?}");
    }

    #[test]
    fn an_empty_record_says_so_alone() {
        for locale in [Locale::En, Locale::Uk] {
            let lines = score_list("", locale);
            assert_eq!(lines.len(), 2, "{lines:?}");
        }
    }
}
