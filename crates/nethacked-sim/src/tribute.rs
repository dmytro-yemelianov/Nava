//! The novels and their tribute (C files.c `choose_passage`, `read_tribute`,
//! `Death_quote`; do_name.c `noveltitle`, `lookup_novel`).

use nethacked_arena::ItemId;
use nethacked_data::lore::{TributeTitle, TRIBUTE};
use nethacked_i18n::{grammar::cap_the, LoreLine};
use nethacked_types::generated::grammar::SIR_TERRY_NOVELS;

use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::world::{say, SimulationWorld};

/// C `Death_quote`'s `death_oid`: the id its passages are counted under.
const DEATH_OID: u32 = 1;

impl SimulationWorld {
    /// C `noveltitle(&novidx)`: a novel's number and title; a draw either
    /// way, kept when `novidx` names no title.
    // C: do_name.c noveltitle
    pub fn noveltitle(&mut self, novidx: Option<usize>) -> (usize, &'static str) {
        let j = self.rn2(SIR_TERRY_NOVELS.len() as u32) as usize;
        let j = novidx.filter(|&n| n < SIR_TERRY_NOVELS.len()).unwrap_or(j);
        (j, SIR_TERRY_NOVELS[j])
    }

    /// C `noveltitle(&book->novelidx)`: the title of `book`, which gets the
    /// drawn one if it has none.
    // C: do_name.c noveltitle
    pub(crate) fn noveltitle_of(&mut self, book: ItemId) -> &'static str {
        let had = self.arena.items[book].obj.novelidx.map(usize::from);
        let (j, title) = self.noveltitle(had);
        self.arena.items[book].obj.novelidx = Some(j as u8);
        title
    }

    /// C `choose_passage(passagecnt, oid)`: one of the passages of `oid` not
    /// shown yet, from 1; all are left again after the last. 0 without any.
    // C: files.c choose_passage
    fn choose_passage(&mut self, passagecnt: u32, oid: u32) -> u32 {
        if passagecnt < 1 {
            return 0;
        }
        // if a different book or we've used up all the passages already,
        // reset in order to have all passages available
        let novel = &self.progress.history.novel;
        if oid != novel.id || novel.count == 0 {
            self.reset_passages(passagecnt, oid);
        }
        let count = self.progress.history.novel.count;
        let idx = self.rn2(count) as usize;
        let novel = &mut self.progress.history.novel;
        let res = novel.pasg[idx];
        // the one chosen is replaced by the last
        novel.count -= 1;
        novel.pasg[idx] = novel.pasg[novel.count as usize];
        res as u32
    }

    /// `choose_passage`'s list of what is left: every passage, or a random
    /// choice of as many as it holds.
    // C: part of files.c choose_passage
    fn reset_passages(&mut self, passagecnt: u32, oid: u32) {
        let mut pasg = self.progress.history.novel.pasg;
        let max = pasg.len() as u32; // C MAXPASSAGES
        if passagecnt <= max {
            for (idx, p) in (0u32..).zip(&mut pasg) {
                *p = if idx < passagecnt { idx as i8 + 1 } else { 0 };
            }
        } else {
            let (mut idx, mut limit) = (0, max);
            for i in 0..passagecnt {
                if self.rn2(passagecnt - i) < limit {
                    pasg[idx] = i as i8 + 1;
                    idx += 1;
                    limit -= 1;
                }
            }
        }
        let novel = &mut self.progress.history.novel;
        (novel.id, novel.count, novel.pasg) = (oid, passagecnt.min(max), pasg);
    }

    /// `read_tribute`'s passage of `title` in `section`: a chosen one's number and lines.
    // C: part of files.c read_tribute
    fn tribute_passage(
        &mut self,
        section: &str,
        title: &str,
        oid: u32,
    ) -> Option<(u32, &'static [&'static str])> {
        let named = |t: &&TributeTitle| {
            t.section.eq_ignore_ascii_case(section) && t.title.eq_ignore_ascii_case(title)
        };
        let found = TRIBUTE.iter().find(named)?;
        let target = self.choose_passage(found.count, oid);
        let passage = found.passages.iter().find(|(n, _)| *n == target)?;
        Some((target, passage.1))
    }

    /// C `read_tribute("books", title, 0, 0, 0, oid)`: a passage of the novel
    /// on a page, and its attribution for `^P`'s list. Whether she grasped anything.
    // C: files.c read_tribute
    pub(crate) fn read_tribute(
        &mut self,
        title: &str,
        oid: u32,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let passage = self.tribute_passage("books", title, oid);
        let (target, lines) = passage.unwrap_or((0, &[]));
        let Some(lastline) = lines.iter().rev().find(|line| !line.is_empty()) else {
            say(
                events,
                &LoreLine::ForeignTranslation(title).text(self.locale),
            );
            return false;
        };
        events.push(GameEvent::Page {
            title: String::new(),
            lines: lines.iter().map(|line| line.to_string()).collect(),
        });
        let mut text = match lastline.contains('[') {
            true => mungspaces(lastline),
            false => format!("[{title}, by Terry Pratchett]"),
        };
        if let Some(end) = text.rfind(']') {
            text.replace_range(end.., &format!("; passage #{target}]"));
        }
        events.push(GameEvent::MsgHistory { text });
        true
    }

    /// C `Death_quote(buf, bufsz)`: a line Death speaks in the novels.
    // C: files.c Death_quote
    pub(crate) fn death_quote(&mut self) -> Option<&'static str> {
        let (_, lines) = self.tribute_passage("Death", "Death Quotes", DEATH_OID)?;
        lines.first().copied().filter(|line| !line.is_empty())
    }
}

/// C `lookup_novel(lookname, idx)`: the title `lookname` means, without its
/// article or in another spelling, whose number goes to `idx`; else the title
/// `idx` has already.
// C: do_name.c lookup_novel
pub(crate) fn lookup_novel(lookname: &str, idx: &mut Option<u8>) -> Option<&'static str> {
    // typed: C compares the wisher's words (do_name.c lookup_novel)
    let is = |name: &str, title: &str| name.eq_ignore_ascii_case(title);
    let the = cap_the(lookname);
    // C: do_name.c NVL_COLOUR_OF_MAGIC
    let lookname = match () {
        () if is(&the, "The Color of Magic") => SIR_TERRY_NOVELS[0],
        () if is(lookname, "Sorcery") => SIR_TERRY_NOVELS[4],
        () if is(lookname, "Masquerade") => SIR_TERRY_NOVELS[17],
        () if is(&the, "The Amazing Maurice") => SIR_TERRY_NOVELS[27],
        () if is(lookname, "Thud") => SIR_TERRY_NOVELS[33],
        () => lookname,
    };
    let the = cap_the(lookname);
    let mut titles = SIR_TERRY_NOVELS.iter();
    if let Some(k) = titles.position(|title| is(lookname, title) || is(&the, title)) {
        *idx = Some(k as u8);
    }
    idx.and_then(|k| SIR_TERRY_NOVELS.get(usize::from(k)).copied())
}
