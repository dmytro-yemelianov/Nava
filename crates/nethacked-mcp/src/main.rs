//! `nethacked-mcp`: the player's seat for an agent, over the Model Context Protocol.
//!
//! It serves the standard streams, or with `--http` the Streamable HTTP transport
//! (`--bind`, `NETHACKED_BIND`, `NETHACKED_TOKEN`). The games are kept in `NETHACKED_GAMES`,
//! else in `mcp` of the data folder. `--pack` adds the rule pack at a path to the installed
//! ones; `NETHACKED_DEV=1` adds the tools of dev mode. `replay FILE` plays the recording of
//! a game again and compares it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nethacked_agent::datadir::data_dir;
use nethacked_agent::netconfig::{resolve_bind_addr, token_from_env, DEFAULT_MCP_BIND};
use nethacked_agent::stage::dev_from_env;
use nethacked_mcp::{replay, run_http, run_stdio, Config, Packs};

const USAGE: &str = "usage: nethacked-mcp [--http] [--bind ADDR] [--pack PATH]...
       nethacked-mcp replay FILE [--pack PATH]...";

#[derive(Default)]
struct Args {
    http: bool,
    packs: Vec<PathBuf>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut value = || rest.next().ok_or_else(|| format!("{arg} takes a value"));
        match arg.as_str() {
            "--http" => parsed.http = true,
            // read by `resolve_bind_addr`
            "--bind" => drop(value()?),
            "--pack" => parsed.packs.push(value()?.into()),
            _ => return Err(format!("unknown argument `{arg}`; {USAGE}")),
        }
    }
    Ok(parsed)
}

fn games_dir() -> PathBuf {
    let named = std::env::var_os("NETHACKED_GAMES").filter(|v| !v.is_empty());
    named.map_or_else(|| data_dir().join("mcp"), PathBuf::from)
}

/// Plays the recording at `file` again and says what it came to.
fn play_again(file: &Path, given: &[PathBuf]) -> Result<(), String> {
    let shown = file.display();
    let text = std::fs::read_to_string(file).map_err(|e| format!("cannot read {shown}: {e}"))?;
    let packs = Packs::new(nethacked_pack::default_packs_dir(), given)?;
    // a line that a stop cut off is not one
    let whole = &text[..text.rfind('\n').map_or(0, |at| at + 1)];
    let done = replay(whole, &packs).map_err(|e| format!("{shown}: {e}"))?;
    let end = match (done.points, &done.end) {
        (Some(points), Some(how)) => format!("{how}, {points} points"),
        _ => "the game goes on".into(),
    };
    println!(
        "the same: turn {}, {end}, save {}{}",
        done.turn,
        done.save,
        match done.unmarked {
            0 => String::new(),
            n => format!(" ({n} calls after the last save were not compared with one)"),
        }
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [first, file, rest @ ..] = args.as_slice() {
        if first == "replay" {
            return play_again(file.as_ref(), &parse(rest)?.packs);
        }
    }
    let parsed = parse(&args)?;
    // Every env value is read here: the games' thread would race with it.
    let config = Config {
        dir: games_dir(),
        packs: Packs::new(nethacked_pack::default_packs_dir(), &parsed.packs)?,
        dev: dev_from_env(),
        live: true,
        costly: Config::COSTLY,
    };
    if !parsed.http {
        return run_stdio(config);
    }
    let env_bind = std::env::var("NETHACKED_BIND").ok();
    let bind = resolve_bind_addr(&args, env_bind, DEFAULT_MCP_BIND);
    run_http(&bind, config, token_from_env())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nethacked-mcp: {e}");
            ExitCode::FAILURE
        }
    }
}
