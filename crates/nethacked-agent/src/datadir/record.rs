//! The record of scores, `xlogfile` and the dumplogs of the data folder.

use std::io;
use std::path::{Path, PathBuf};

use nethacked_data::ruleset::RulesetRef;

use super::files::{safe_name, write_whole};
use crate::host_store::scores_ruleset;
use crate::topten::{insert_entry, parse_record, record_text, TopTenEntry};
use crate::{AgentSession, EndSummary};

/// `(year, yyyymmdd)` of a Unix time in seconds (proleptic Gregorian, UTC).
fn civil_date(secs: u64) -> (i32, u32) {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year as i32, (year * 10_000 + month * 100 + day) as u32)
}

/// Where the record, `xlogfile` and the dumplogs of a game of `ruleset` are, in the data
/// folder `dir`: `dir` itself for the original's rules, else `scores/<ruleset>` in it.
pub fn scores_dir(dir: &Path, ruleset: &RulesetRef) -> PathBuf {
    match scores_ruleset(ruleset) {
        None => dir.to_path_buf(),
        Some(name) => dir.join("scores").join(name),
    }
}

/// [`scores_dir`] of the rules this game is played by.
pub fn scores_dir_of(dir: &Path, session: &AgentSession) -> PathBuf {
    scores_dir(dir, &session.world().ruleset_ref)
}

pub fn record_path(dir: &Path) -> PathBuf {
    dir.join("record")
}

/// The record file's entries; a missing or garbled file reads as empty.
pub fn read_record(dir: &Path) -> Vec<TopTenEntry> {
    let text = std::fs::read(record_path(dir)).unwrap_or_default();
    parse_record(&String::from_utf8_lossy(&text))
}

/// `(year, yyyymmdd, hhmmss)` from the output of `date +%Y%m%d%H%M%S`.
#[cfg(any(test, not(windows)))]
fn parse_local_stamp(out: &str) -> Option<(i32, u32, u32)> {
    let text = out.trim();
    if text.len() != 14 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let date: u32 = text[..8].parse().ok()?;
    let time: u32 = text[8..].parse().ok()?;
    if time / 10_000 > 23 || time / 100 % 100 > 59 || time % 100 > 60 {
        return None;
    }
    Some(((date / 10_000) as i32, date, time))
}

/// `(year, yyyymmdd, hhmmss)` of `secs` since 1970.
fn stamp_of(secs: i64) -> (i32, u32, u32) {
    let secs = u64::try_from(secs).unwrap_or(0);
    let (year, date) = civil_date(secs);
    let day = secs % 86_400;
    let time = day / 3_600 * 10_000 + day / 60 % 60 * 100 + day % 60;
    (year, date, time as u32)
}

/// Now in UTC, seconds since 1970.
fn utc_secs() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

/// Now in local time, date and time from one `date` call so they cannot
/// disagree (C `calendar.c yyyymmdd`, `hhmmss` use `localtime`); UTC when the
/// system `date` is not there.
#[cfg(not(windows))]
fn local_stamp() -> (i32, u32, u32) {
    let local = std::process::Command::new("date")
        .arg("+%Y%m%d%H%M%S")
        .output()
        .ok()
        .and_then(|o| parse_local_stamp(&String::from_utf8_lossy(&o.stdout)));
    local.unwrap_or_else(|| stamp_of(utc_secs()))
}

/// Now in local time, by the system's zone; UTC when it cannot be told.
// C: calendar.c yyyymmdd, hhmmss
#[cfg(windows)]
fn local_stamp() -> (i32, u32, u32) {
    stamp_of(utc_secs() + crate::host_time::system_offset().unwrap_or(0))
}

/// Give the session the year, the date and the record of its rules that it ends against,
/// from the data folder `dir`. Called
/// again when the end flow starts: C takes the time in `really_done`.
pub fn set_end_context(session: &mut AgentSession, dir: &Path) {
    let (year, date, time) = local_stamp();
    let own = scores_dir_of(dir, session);
    session.set_end_context(year, date, read_record(&own));
    session.set_end_time(time);
}

/// [`set_end_context`] with the host's time `now`, local seconds since 1970, and the record's
/// text given: what a recording of a game says, so that its end is made again.
pub fn set_end_context_at(session: &mut AgentSession, now: i64, record: &str) {
    let (year, date, time) = stamp_of(now);
    session.set_end_context(year, date, parse_record(record));
    session.set_end_time(time);
}

/// Add this game's line to the record file (C `topten`'s rewrite).
pub fn update_record(dir: &Path, line: &str) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    // held until this returns
    let _lock = lock_record(dir)?;
    let mut list = read_record(dir);
    if let Some(entry) = parse_record(line).pop() {
        insert_entry(&mut list, entry);
    }
    write_whole(&record_path(dir), record_text(&list).as_bytes())
}

/// Adds the game's line to the `xlogfile` in `dir`.
// C: topten.c topten (`fopen_datafile(XLOGFILE, "a", SCOREPREFIX)`)
pub fn append_xlog(dir: &Path, line: &str) -> io::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let mut file = std::fs::OpenOptions::new();
    let mut file = file.create(true).append(true).open(dir.join("xlogfile"))?;
    file.write_all(line.as_bytes())
}

/// Waits for the record's lock: one game reads and rewrites it at a time. The system drops
/// the lock of a process that died. Without `flock` the file is only opened.
// C: files.c lock_file
fn lock_record(dir: &Path) -> io::Result<std::fs::File> {
    let lock = std::fs::File::create(dir.join("record_lock"))?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: the descriptor is that of `lock`, which is open
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(lock)
}

/// Writes `dumplog/<name>-<turn>.txt`. Games of one name can end on one turn: the second
/// takes `-2`, and so on, so that none is written over.
// decided: C names the file for the game's start second (`%d`); the turn and a number need
// no clock
fn write_dumplog(dir: &Path, name: &str, turn: u64, text: &str) -> io::Result<()> {
    use std::io::Write;
    let folder = dir.join("dumplog");
    std::fs::create_dir_all(&folder)?;
    let stem = format!("{}-{turn}", safe_name(name));
    let mut file = std::fs::OpenOptions::new();
    let file = file.write(true).create_new(true);
    let mut path = folder.join(format!("{stem}.txt"));
    let mut n = 1;
    loop {
        match file.open(&path) {
            Ok(mut new) => return new.write_all(text.as_bytes()),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                n += 1;
                path = folder.join(format!("{stem}-{n}.txt"));
            }
            Err(e) => return Err(e),
        }
    }
}

/// Keeps what the end of `session`'s game produced in the data folder `dir`, under its
/// rules: the line of the record, that of `xlogfile` and the dumplog.
pub fn keep_end(dir: &Path, session: &AgentSession, summary: &EndSummary) -> io::Result<()> {
    let own = scores_dir_of(dir, session);
    update_record(&own, &summary.record_line)?;
    append_xlog(&own, &summary.xlog_line)?;
    let view = session.view();
    write_dumplog(&own, view.hero_name(), view.turn(), &summary.dumplog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_date(0), (1970, 19_700_101));
        assert_eq!(civil_date(1796860800), (2026, 20_261_210));
        assert_eq!(civil_date(951_782_400), (2000, 20_000_229));
    }

    #[test]
    fn local_stamp_parses_date_output_only() {
        assert_eq!(
            parse_local_stamp("20270101142305\n"),
            Some((2027, 20_270_101, 142_305))
        );
        assert_eq!(
            parse_local_stamp("20270101000000"),
            Some((2027, 20_270_101, 0))
        );
        assert_eq!(parse_local_stamp("20270101246000"), None);
        assert_eq!(parse_local_stamp("2027-01-01"), None);
        assert_eq!(parse_local_stamp("20270101"), None);
        assert_eq!(parse_local_stamp(""), None);
        let (year, date, time) = local_stamp();
        assert_eq!(year as u32, date / 10_000);
        assert!(time / 10_000 < 24);
    }

    #[test]
    fn a_dumplog_is_not_written_over() {
        let dir = std::env::temp_dir().join(format!("nh-dump-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for text in ["first", "second", "third"] {
            write_dumplog(&dir, "Hero", 4, text).unwrap();
        }
        let read = |name: &str| std::fs::read_to_string(dir.join("dumplog").join(name)).unwrap();
        assert_eq!(read("Hero-4.txt"), "first");
        assert_eq!(read("Hero-4-2.txt"), "second");
        assert_eq!(read("Hero-4-3.txt"), "third");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn garbled_or_missing_record_reads_empty_and_is_rewritten() {
        let dir = std::env::temp_dir().join(format!("nh-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(read_record(&dir).is_empty());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(record_path(&dir), [0xff, 0xfe, b'x', b'\n', 0, 1]).unwrap();
        assert!(read_record(&dir).is_empty());
        update_record(&dir, "garbage").unwrap();
        assert!(read_record(&dir).is_empty());
        assert!(record_path(&dir).exists());
        write_dumplog(&dir, "a b", 5, "log").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("dumplog/a_b-5.txt")).unwrap(),
            "log"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
