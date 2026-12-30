//! The states in brackets after a name, "(іржава)", which agree with its case.

/// Where in the brackets the words after a head are.
#[derive(Default)]
pub(super) struct Marks {
    inside: bool,
    /// The next word opens a mark of its own.
    opens: bool,
}

impl Marks {
    /// `word` as `case` has it: a mark of one adjective ("іржава", "дуже
    /// іржава") is declined, any other stays.
    pub(super) fn said(&mut self, word: &str, case: impl Fn(&str) -> Option<String>) -> String {
        let bare = word.trim_start_matches('(');
        if bare.len() < word.len() {
            (self.inside, self.opens) = (true, true);
        }
        let core = bare.trim_end_matches([')', ',', '.', '!', '?', ':', ';', '…']);
        let after = &bare[core.len()..];
        let closes = after.contains([')', ',']);
        let alone = self.inside && self.opens && closes;
        let said = alone.then(|| case(core)).flatten();
        let strength = core == "дуже" || core == "геть";
        self.opens = closes || (self.opens && strength);
        self.inside = self.inside && !after.contains(')');
        match said {
            Some(said) => format!("{}{said}{after}", &word[..word.len() - bare.len()]),
            None => word.into(),
        }
    }
}
