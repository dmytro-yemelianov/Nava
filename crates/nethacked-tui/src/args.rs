use nethacked_i18n::Locale;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuiArgs {
    pub locale: Locale,
    pub seed: u64,
    pub pack_path: Option<std::path::PathBuf>,
    /// Dev mode (`--dev` or `NETHACKED_DEV=1`): the `stage` action is allowed.
    pub dev: bool,
    /// `--stage JSON` (dev mode only): staged once, before the first turn.
    pub stage: Option<String>,
    /// `--pet dog|cat|horse|none|random`: the starting pet; `None` is C's choice.
    pub pet: Option<nethacked_data::PetType>,
    /// `-u NAME` or `--name NAME`, with C's suffixes (`Ann-Wiz-Elf-Fem-Cha`, which pick and are
    /// not asked); else the login name.
    pub name: String,
    /// `-X`: the explore mode, as C's; the start's `!` turns it too.
    pub explore: bool,
    /// `--no-motion`: the effects a step draws for a moment are not shown.
    pub no_motion: bool,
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
    nethacked_pack::default_packs_dir()
        .and_then(|d| nethacked_pack::resolve_installed(&d, val))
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
}

impl Switches {
    /// Turns on what `flag` names; false for another argument.
    fn take(&mut self, flag: &str) -> bool {
        match flag {
            "--dev" => self.dev = true,
            "-X" => self.explore = true,
            // no brief effect is drawn over the map
            "--no-motion" => self.no_motion = true,
            _ => return false,
        }
        true
    }
}

pub fn parse_args(args: &[String]) -> Result<TuiArgs, String> {
    let mut locale = Locale::En;
    let mut seed = None;
    let mut pack_path = None;
    let mut switches = Switches {
        dev: nethacked_agent::stage::dev_from_env(),
        ..Default::default()
    };
    let mut stage = None;
    let mut pet = None;
    let mut name = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" | "-l" => {
                locale = Locale::parse(value(args, i, "Missing language code after --lang")?);
                i += 1;
            }
            "--uk" => locale = Locale::Uk,
            "--en" => locale = Locale::En,
            "--seed" | "-s" => {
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
                pet = Some(nethacked_agent::parse_pettype(Some(val))?);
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
        name: name.unwrap_or_else(login_name),
        explore: switches.explore,
        no_motion: switches.no_motion,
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
        assert_eq!(parse_seed_args(&s(&["nethacked"])), Ok(None));
        assert_eq!(
            parse_seed_args(&s(&["nethacked", "--seed", "99"])),
            Ok(Some(99))
        );
        assert!(parse_seed_args(&s(&["nethacked", "--seed"])).is_err());
        assert!(parse_seed_args(&s(&["nethacked", "--seed", "x"])).is_err());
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
            Ok(Some(nethacked_data::PetType::Cat))
        );
        assert!(pet(&["n", "--pet", "bird"]).is_err());
        assert!(pet(&["n", "--pet"]).is_err());
    }

    #[test]
    fn test_parse_args_pack_missing() {
        let res = parse_args(&s(&["nethacked", "--pack", "missing.nhpack"]));
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(err.contains("missing.nhpack"));
    }

    #[test]
    fn parse_args_resolves_installed_pack_by_id() {
        let dir = std::env::temp_dir().join("nethacked-tui-packs");
        let _ = std::fs::remove_dir_all(&dir);
        let hard =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/examples/hard-mode");
        let inst = nethacked_pack::install_pack(&hard, &dir, false).unwrap();
        // Only this test sets NETHACKED_PACKS_DIR.
        std::env::set_var("NETHACKED_PACKS_DIR", &dir);
        let res = parse_args(&s(&["nethacked", "--pack", &inst.id]));
        std::env::remove_var("NETHACKED_PACKS_DIR");
        let parsed = res.expect("installed id resolves");
        assert_eq!(parsed.pack_path.as_deref(), Some(inst.path.as_path()));
    }
}
