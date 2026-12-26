//! The lines of enlightenment, which conduct and the achievements write
//! through too.

// not modelled: Ukrainian composition of these lines, which C builds from
// English pieces (M8)

/// C's `ge.en_win` and `final`: the lines written so far, and whether the game
/// is over, which puts them in the past tense.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Enlightenment {
    pub past: bool,
    pub lines: Vec<String>,
}

/// C `contra[]` of `enlght_line`.
const CONTRACTIONS: [(&str, &str); 6] = [
    (" are not ", " aren't "),
    (" were not ", " weren't "),
    (" have not ", " haven't "),
    (" had not ", " hadn't "),
    (" can not ", " can't "),
    (" could not ", " couldn't "),
];

impl Enlightenment {
    pub fn new(past: bool) -> Self {
        Self {
            past,
            lines: Vec::new(),
        }
    }

    /// A menu and a window take the same line.
    // C: insight.c enlght_out
    pub fn out(&mut self, buf: &str) {
        self.lines.push(buf.to_string());
    }

    /// C `strstri` finds " not " in any case; `strsubst` replaces the first
    /// of each pair as written.
    // C: insight.c enlght_line
    pub fn line(&mut self, start: &str, middle: &str, end: &str, ps: &str) {
        let mut buf = format!(" {start}{middle}{end}{ps}.");
        if buf.to_ascii_lowercase().contains(" not ") {
            for (two, one) in CONTRACTIONS {
                buf = buf.replacen(two, one, 1);
            }
        }
        self.out(&buf);
    }

    /// C `enl_msg`.
    // C: insight.c enl_msg
    pub fn msg(&mut self, prefix: &str, present: &str, past: &str, suffix: &str, ps: &str) {
        let verb = if self.past { past } else { present };
        self.line(prefix, verb, suffix, ps);
    }

    // C: insight.c you_are
    pub fn you_are(&mut self, attr: &str, ps: &str) {
        self.msg("You ", "are ", "were ", attr, ps);
    }

    // C: insight.c you_have
    pub fn you_have(&mut self, attr: &str, ps: &str) {
        self.msg("You ", "have ", "had ", attr, ps);
    }

    // C: insight.c you_can
    pub fn you_can(&mut self, attr: &str, ps: &str) {
        self.msg("You ", "can ", "could ", attr, ps);
    }

    // C: insight.c you_have_been
    pub fn you_have_been(&mut self, goodthing: &str) {
        self.msg("You ", "have been ", "were ", goodthing, "");
    }

    // C: insight.c you_have_never
    pub fn you_have_never(&mut self, badthing: &str) {
        self.msg("You ", "have never ", "never ", badthing, "");
    }

    // C: insight.c you_have_X
    pub fn you_have_x(&mut self, something: &str) {
        self.msg("You ", "have ", "", something, "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tense_and_the_contraction_follow_c() {
        let mut now = Enlightenment::new(false);
        now.you_are("not hungry", "");
        now.you_have_never("died");
        let mut end = Enlightenment::new(true);
        end.you_can("not swim", "");
        end.you_have_x("an amulet");
        assert_eq!(now.lines, [" You aren't hungry.", " You have never died."]);
        assert_eq!(end.lines, [" You couldn't swim.", " You an amulet."]);
    }
}
