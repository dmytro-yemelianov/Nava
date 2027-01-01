//! `nava-watch`: a window in which a game is watched that an agent plays through `nava-mcp`:
//! all that is round the hero, the map, what the agent does and why it says it does so.

mod art;
mod board;
mod feed;
mod frame;
mod paint;
mod playback;
mod shot;
mod show;
#[cfg(test)]
mod tests;
mod window;
mod words;

use std::path::PathBuf;
use std::process::ExitCode;

use nava_mcp::{games_dir, Packs};
use nava_types::Locale;

use feed::Which;
use show::Show;

const USAGE: &str = "usage: nava-watch [GAME] [--lang en|uk] [--pack PATH]...
                  [--shot FILE.png [--at N] [--size WIDTHxHEIGHT]]

GAME is a recording or the id of a game of nava-mcp; without it the newest game is
shown, and each new one as it begins. --shot draws one moment into a file and opens
no window: the last moment, or the one numbered N.";

#[derive(Debug, Default, PartialEq, Eq)]
struct Args {
    game: Option<String>,
    lang: Option<Locale>,
    packs: Vec<PathBuf>,
    shot: Option<PathBuf>,
    at: Option<usize>,
    size: Option<(usize, usize)>,
    help: bool,
}

/// The sides of a picture; not so large that it cannot be held.
fn size(text: &str) -> Option<(usize, usize)> {
    let (w, h) = text.split_once('x')?;
    let side = |s: &str| s.parse().ok().filter(|n| (1..=8192).contains(n));
    Some((side(w)?, side(h)?))
}

/// The file of a picture. Another name is a mistake, such as a recording to be drawn.
fn picture(name: &str) -> Result<PathBuf, String> {
    let file = PathBuf::from(name);
    let png = file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    png.then_some(file)
        .ok_or_else(|| format!("--shot takes a name that ends in .png, not {name}"))
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut value = || rest.next().ok_or_else(|| format!("{arg} takes a value"));
        match arg.as_str() {
            "--help" | "-h" => parsed.help = true,
            "--lang" => {
                parsed.lang = Some(match value()?.as_str() {
                    "en" => Locale::En,
                    "uk" => Locale::Uk,
                    other => return Err(format!("--lang is en or uk, not {other}")),
                });
            }
            "--pack" => parsed.packs.push(value()?.into()),
            "--shot" => parsed.shot = Some(picture(value()?)?),
            "--at" => parsed.at = Some(value()?.parse().map_err(|_| "--at takes a number")?),
            "--size" => parsed.size = Some(size(value()?).ok_or("--size is like 1280x760")?),
            _ if arg.starts_with('-') || parsed.game.is_some() => {
                return Err(format!("unknown argument `{arg}`\n{USAGE}"));
            }
            _ => parsed.game = Some(arg.clone()),
        }
    }
    Ok(parsed)
}

/// The game that `game` names: a file, or the id of a game of the server.
fn which(game: Option<&str>) -> Result<Which, String> {
    let dir = games_dir();
    let Some(game) = game else {
        return Ok(Which::Newest(dir));
    };
    let file = PathBuf::from(game);
    if file.is_file() {
        return Ok(Which::File(file));
    }
    let id = game.chars().all(|c| c.is_ascii_alphanumeric());
    let of_server = dir.join("games").join(format!("{game}.record"));
    match id && of_server.is_file() {
        true => Ok(Which::File(of_server)),
        false => Err(format!("no recording and no game {game}")),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = parse(&args)?;
    if args.help {
        println!("{USAGE}");
        return Ok(());
    }
    let which = which(args.game.as_deref())?;
    let packs = Packs::new(nava_pack::default_packs_dir(), &args.packs)?;
    let show = Show::new(art::load()?, args.lang);
    match args.shot {
        Some(file) => shot::take(show, which, packs, args.at, args.size, &file),
        None => window::run(show, which, packs),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nava-watch: {e}");
            ExitCode::FAILURE
        }
    }
}
