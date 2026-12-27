//! `-s`: the parts of the score list one asks for on the command line.

use nethacked_data::choice_ok::{str2race, str2role};
use nethacked_i18n::Messages;
use nethacked_types::Locale;

use super::list::{outentry, outheader};
use super::{clip, TopTenEntry, NAMSZ, VERSION};

/// Whether `t1`, the `rank`th of the record, is one of those that `players` ask for: the
/// criteria add up. With none, those of the user `uid`.
// C: topten.c score_wanted
fn score_wanted(
    current_ver: bool,
    rank: usize,
    t1: &TopTenEntry,
    players: &[String],
    uid: i32,
) -> bool {
    if current_ver && t1.version != VERSION {
        return false;
    }
    if players.is_empty() && t1.uid == uid {
        return true;
    }
    // typed: the names on the command line (C: topten.c score_wanted)
    let named = |name: &str| name == "all" || clip(name, NAMSZ) == t1.name;
    let mut args = players.iter();
    while let Some(arg) = args.next() {
        let arg = match arg.strip_prefix("-u") {
            Some(name) if !name.is_empty() => name,
            _ => arg,
        };
        if matches!(arg, "-p" | "-r" | "-u") && !args.as_slice().is_empty() {
            let next = args.next().map_or("", String::as_str);
            let wanted = match arg {
                "-p" => str2role(next) == str2role(&t1.plrole),
                "-r" => str2race(next) == str2race(&t1.plrace),
                _ => named(next),
            };
            if wanted {
                return true;
            }
            continue;
        }
        let letter = arg.strip_prefix('-').filter(|l| l.chars().count() == 1);
        let digits = arg.find(|c: char| !c.is_ascii_digit());
        let digits = &arg[..digits.unwrap_or(arg.len())];
        // a number is the last rank of those wanted
        let top = digits.parse().is_ok_and(|last| rank <= last);
        if named(arg) || letter.is_some_and(|l| t1.plrole.starts_with(l)) || top {
            return true;
        }
    }
    false
}

/// The lines of `nethack -s`, with the arguments `args` that follow it: those of the entries of
/// `record` that are wanted, or how to ask. `-v` first takes the entries of every version;
/// `program` is the name in the usage line.
// C: topten.c prscore
pub fn prscore(
    record: &[TopTenEntry],
    args: &[String],
    program: &str,
    locale: Locale,
) -> Vec<String> {
    let (current_ver, players) = match args.split_first() {
        Some((v, rest)) if v == "-v" => (false, rest),
        _ => (true, args),
    };
    let ranked = (1..).zip(record);
    let wanted: Vec<_> = ranked
        .filter(|(rank, t1)| score_wanted(current_ver, *rank, t1, players, 0))
        .collect();
    let mut out = vec![String::new()];
    if !wanted.is_empty() {
        out.push(outheader(locale));
        out.extend(
            wanted
                .into_iter()
                .flat_map(|(rank, t1)| outentry(rank, t1, 0, locale)),
        );
        return out;
    }
    out.push(Messages::no_scores_for(
        &asked_for(players),
        players.len(),
        current_ver,
        locale,
    ));
    out.extend(Messages::scores_usage(program, locale));
    out
}

/// The `players` in the line that finds none, without their `-u`.
// C: topten.c prscore
fn asked_for(players: &[String]) -> String {
    let mut out = String::new();
    for (i, player) in players.iter().enumerate() {
        let name = player.strip_prefix("-u").unwrap_or(player);
        if name.is_empty() {
            continue;
        }
        out.push_str(name);
        if i + 1 < players.len() {
            // typed: an option of the command line (C: topten.c prscore)
            out.push(if matches!(name, "-p" | "-r") {
                ' '
            } else {
                ':'
            });
        }
    }
    out
}
