//! What an option and a name of `paranoid_confirmation` are (C `struct allopt_t`, `paranoia[]`);
//! the rows are generated into [`crate::option_defaults`].

/// One option of include/optlist.h.
#[derive(Debug, Clone, Copy)]
pub struct OptionInfo {
    pub name: &'static str,
    /// C `CompOpt`: it takes a value.
    pub compound: bool,
    /// C `OptS_*`, the heading of the option menu.
    pub section: &'static str,
    /// Empty where C has none.
    pub description: &'static str,
    /// C `negateok`: `!name` is allowed.
    pub negate_ok: bool,
    /// Taken only at the start of a game (`set_in_config`, `set_gameview`).
    pub start_only: bool,
    /// C `minmatch`: the characters that name it.
    pub min_match: usize,
    /// Another name, empty for none.
    pub alias: &'static str,
}

/// One row of C `paranoia[]`.
#[derive(Debug, Clone, Copy)]
pub struct ParanoiaName {
    pub name: &'static str,
    pub min_len: usize,
    pub synonym: &'static str,
    pub syn_len: usize,
    /// The bits it sets; 0 is "none", all of them "all".
    pub mask: u32,
    pub help: &'static str,
}
