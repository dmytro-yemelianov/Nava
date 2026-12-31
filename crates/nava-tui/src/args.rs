use nava_i18n::Locale;
use nava_sim::askname::plname_line;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuiArgs {
    pub locale: Locale,
    pub seed: u64,
    pub pack_path: Option<std::path::PathBuf>,
    /// Dev mode (`--dev` or `NAVA_DEV=1`): the `stage` action is allowed.
    pub dev: bool,
    /// `--stage JSON` (dev mode only): staged once, before the first turn.
    pub stage: Option<String>,
    /// `--pet dog|cat|horse|none|random`: the starting pet; `None` is C's choice.
    pub pet: Option<nava_data::PetType>,
    /// `-u NAME` or `--name NAME`, with C's suffixes (`Ann-Wiz-Elf-Fem-Cha`, which pick and are
    /// not asked); else the login name.
    pub name: String,
    /// `-X`: the explore mode, as C's; the start's `!` turns it too.
    pub explore: bool,
    /// `--no-motion`: the effects a step draws for a moment are not shown.
    pub no_motion: bool,
    /// `-s` or `--scores`, with what follows it: the scores are listed and no game starts.
    pub scores: Option<Vec<String>>,
    /// `--handbook`, with the words to search for after it: no game starts.
    pub handbook: Option<Vec<String>>,
    /// `--packs`: the rule packs first, to choose the rules of the game and to edit them.
    pub packs: bool,
}

/// The login name, which C takes for hers when `-u` gives none.
fn login_name() -> String {
    ["USER", "USERNAME"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|v| !v.is_empty()))
        .unwrap_or_else(|| "player".into())
}

/// A `--pack` value: a path, else an installed pack id.
fn resolve_pack(val: &str) -> Result<std::path::PathBuf, String> {
    let pb = std::path::PathBuf::from(val);
    if pb.exists() {
        return Ok(pb);
    }
    nava_pack::default_packs_dir()
        .and_then(|d| nava_pack::resolve_installed(&d, val))
        .map(|p| p.path)
        .ok_or_else(|| format!("Rule pack not found: {val} (not a path or installed pack id)"))
}

/// The argument after the flag at `i`, or `missing`.
fn value<'a>(args: &'a [String], i: usize, missing: &str) -> Result<&'a String, String> {
    args.get(i + 1).ok_or_else(|| missing.to_string())
}

fn seed_of(val: &str) -> Result<u64, String> {
    val.parse::<u64>()
        .map_err(|_| format!("invalid --seed value: {val}"))
}

/// The seed of a game that is given none.
fn time_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42)
}

/// The arguments that only turn something on.
#[derive(Default)]
struct Switches {
    dev: bool,
    explore: bool,
    no_motion: bool,
    packs: bool,
}

impl Switches {
    /// What the environment turned on.
    fn at_start() -> Self {
        Self {
            dev: nava_agent::stage::dev_from_env(),
            ..Default::default()
        }
    }

    /// Turns on what `flag` names; false for another argument.
    fn take(&mut self, flag: &str) -> bool {
        match flag {
            "--dev" => self.dev = true,
            "-X" => self.explore = true,
            "--packs" => self.packs = true,
            // no brief effect is drawn over the map
            "--no-motion" => self.no_motion = true,
            _ => return false,
        }
        true
    }
}

/// The arguments before `-s` or `--scores`, and what prscore reads after it.
// C: sys/unix/unixmain.c early_options, topten.c prscore ("-s<anything>" too)
fn split_scores(args: &[String]) -> (&[String], Option<Vec<String>>) {
    let of_scores = |a: &String| a == "--scores" || a.starts_with("-s");
    let Some(at) = args.iter().position(of_scores) else {
        return (args, None);
    };
    let glued = args[at].strip_prefix("-s").filter(|g| !g.is_empty());
    let rest = glued.map(String::from).into_iter();
    let rest = rest.chain(args[at + 1..].iter().cloned()).collect();
    (&args[..at], Some(rest))
}

/// The arguments before `--handbook`, and the words after it.
fn split_handbook(args: &[String]) -> (&[String], Option<Vec<String>>) {
    match args.iter().position(|a| a == "--handbook") {
        Some(at) => (&args[..at], Some(args[at + 1..].to_vec())),
        None => (args, None),
    }
}

pub fn parse_args(args: &[String]) -> Result<TuiArgs, String> {
    let (args, handbook) = split_handbook(args);
    let (args, scores) = split_scores(args);
    let mut locale = Locale::En;
    let mut seed = None;
    let mut pack_path = None;
    let mut switches = Switches::at_start();
    let (mut stage, mut pet, mut name) = (None, None, None);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" | "-l" => {
                locale = Locale::parse(value(args, i, "Missing language code after --lang")?);
                i += 1;
            }
            "--uk" | "--en" => locale = Locale::parse(&args[i][2..]),
            "--seed" => {
                seed = Some(seed_of(value(args, i, "--seed requires a numeric value")?)?);
                i += 1;
            }
            "--pack" => {
                let val = value(args, i, "--pack requires a file path or installed pack id")?;
                pack_path = Some(resolve_pack(val)?);
                i += 1;
            }
            "--pet" => {
                let val = value(args, i, "--pet requires dog, cat, horse, none or random")?;
                pet = Some(nava_agent::parse_pettype(Some(val))?);
                i += 1;
            }
            "--name" | "-u" => {
                name = Some(value(args, i, "-u requires a name")?.clone());
                i += 1;
            }
            flag if switches.take(flag) => {}
            "--stage" => {
                stage = Some(value(args, i, "--stage requires a JSON argument")?.clone());
                i += 1;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }

    Ok(TuiArgs {
        locale,
        seed: seed.unwrap_or_else(time_seed),
        pack_path,
        dev: switches.dev,
        stage,
        pet,
        name: plname_line(&name.unwrap_or_else(login_name)),
        explore: switches.explore,
        no_motion: switches.no_motion,
        scores,
        handbook,
        packs: switches.packs,
    })
}

/// Parse `--seed N` from the argument list.
#[cfg(test)]
fn parse_seed_args(args: &[String]) -> Result<Option<u64>, String> {
    let Some(pos) = args.iter().position(|a| a == "--seed") else {
        return Ok(None);
    };
    let val = args
        .get(pos + 1)
        .ok_or_else(|| "--seed requires a numeric value".to_string())?;
    val.parse::<u64>()
        .map(Some)
        .map_err(|_| format!("invalid --seed value: {val}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn seed_flag() {
        assert_eq!(parse_seed_args(&s(&["nava"])), Ok(None));
        assert_eq!(parse_seed_args(&s(&["nava", "--seed", "99"])), Ok(Some(99)));
        assert!(parse_seed_args(&s(&["nava", "--seed"])).is_err());
        assert!(parse_seed_args(&s(&["nava", "--seed", "x"])).is_err());
    }

    // C: unixmain.c process_options, -X
    #[test]
    fn explore_flag() {
        let explore = |v: &[&str]| parse_args(&s(v)).map(|a| a.explore);
        assert_eq!(explore(&["n"]), Ok(false));
        assert_eq!(explore(&["n", "-X"]), Ok(true));
    }

    #[test]
    fn pet_flag() {
        let pet = |v: &[&str]| parse_args(&s(v)).map(|a| a.pet);
        assert_eq!(pet(&["n"]), Ok(None));
        assert_eq!(
            pet(&["n", "--pet", "cat"]),
            Ok(Some(nava_data::PetType::Cat))
        );
        assert!(pet(&["n", "--pet", "bird"]).is_err());
        assert!(pet(&["n", "--pet"]).is_err());
    }

    #[test]
    fn test_parse_args_pack_missing() {
        let res = parse_args(&s(&["nava", "--pack", "missing.nhpack"]));
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(err.contains("missing.nhpack"));
    }

    #[test]
    fn parse_args_resolves_installed_pack_by_id() {
        let dir = std::env::temp_dir().join("nava-tui-packs");
        let _ = std::fs::remove_dir_all(&dir);
        let hard =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/examples/hard-mode");
        let inst = nava_pack::install_pack(&hard, &dir, false).unwrap();
        // Only this test sets NAVA_PACKS_DIR.
        std::env::set_var("NAVA_PACKS_DIR", &dir);
        let res = parse_args(&s(&["nava", "--pack", &inst.id]));
        std::env::remove_var("NAVA_PACKS_DIR");
        let parsed = res.expect("installed id resolves");
        assert_eq!(parsed.pack_path.as_deref(), Some(inst.path.as_path()));
    }

    // C: sys/unix/unixmain.c early_options, topten.c prscore
    #[test]
    fn scores_take_the_rest_of_the_line_and_seed_keeps_its_long_name() {
        let parse = |line: &[&str]| parse_args(&s(line)).unwrap();
        let of = |line: &[&str]| parse(line).scores.map(|v| v.join(" "));
        assert_eq!(of(&["nava", "-s"]), Some("".into()));
        assert_eq!(of(&["nava", "-sall"]), Some("all".into()));
        let long = ["nava", "-u", "Ann", "--scores", "-v", "Bo"];
        assert_eq!(of(&long), Some("-v Bo".into()));
        assert_eq!(parse(&long).name, "Ann");
        assert_eq!(of(&["nava", "--seed", "3"]), None);
    }

    #[test]
    fn the_rule_packs_are_asked_for() {
        let parse = |line: &[&str]| parse_args(&s(line)).unwrap();
        assert!(!parse(&["nava"]).packs);
        assert!(parse(&["nava", "--packs", "--uk"]).packs);
    }

    #[test]
    fn the_handbook_takes_the_rest_of_the_line_to_search_for() {
        let parse = |line: &[&str]| parse_args(&s(line)).unwrap();
        let asked = parse(&["nava", "--uk", "--handbook", "long", "-s"]);
        assert_eq!(asked.handbook, Some(s(&["long", "-s"])));
        assert_eq!((asked.scores, asked.locale), (None, Locale::Uk));
        assert_eq!(parse(&["nava"]).handbook, None);
    }

    // C: global.h PL_NSIZ, hacklib.c mungspaces
    #[test]
    fn a_name_is_one_short_line() {
        let named = |name: &str| parse_args(&s(&["nava", "-u", name])).unwrap().name;
        assert_eq!(named("Ann\tof Rivia-Wiz"), "Ann of Rivia-Wiz");
        assert_eq!(named(&"A".repeat(300)), "A".repeat(31));
    }
}
