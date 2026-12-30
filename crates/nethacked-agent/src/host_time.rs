//! The host's local time, which a frontend gives the session at its start:
//! C's night, moon and Friday the 13th. The engine reads no clock. In the
//! browser the page reads it (`startClockJson`): there is none to read here.

use crate::session::AgentSession;

/// Local time as seconds since 1970-01-01 00:00 of the host's zone (C
/// `getlt`). The zone's offset is the system's on Windows, else what `date +%z`
/// says; where that cannot be asked, UTC. A harness fixes it with `NETHACKED_TIME`, the same seconds: a
/// test of a whole program must not change with the moon.
// C: calendar.c getlt
#[cfg(not(target_arch = "wasm32"))]
pub fn local_now() -> i64 {
    let fixed = std::env::var("NETHACKED_TIME").ok();
    if let Some(at) = fixed.and_then(|t| t.parse().ok()) {
        return at;
    }
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let utc = since.map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    utc + zone_offset()
}

/// The seconds the host's zone is ahead of UTC.
#[cfg(not(target_arch = "wasm32"))]
pub fn host_zone() -> i64 {
    zone_offset()
}

/// The zone's offset, asked once: each command reads the time.
#[cfg(not(target_arch = "wasm32"))]
fn zone_offset() -> i64 {
    static OFFSET: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *OFFSET.get_or_init(asked_offset)
}

#[cfg(not(target_arch = "wasm32"))]
fn asked_offset() -> i64 {
    system_offset().unwrap_or(0)
}

/// The seconds the host's zone is ahead of UTC now; `None` where that cannot be told. Both
/// the clock and the date of an end ask here on Windows, which has no `date` program.
#[cfg(windows)]
pub(crate) fn system_offset() -> Option<i64> {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    let mut zone = TIME_ZONE_INFORMATION::default();
    // SAFETY: the call writes the one struct it is given, which lives through it
    let id = unsafe { GetTimeZoneInformation(&mut zone) };
    offset_of_bias(id, zone.Bias, zone.StandardBias, zone.DaylightBias)
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
pub(crate) fn system_offset() -> Option<i64> {
    let out = std::process::Command::new("date")
        .arg("+%z")
        .output()
        .ok()?;
    offset_of(String::from_utf8_lossy(&out.stdout).trim())
}

/// The seconds east of UTC by what `GetTimeZoneInformation` returns and writes. Windows has
/// UTC = local time + bias, in minutes; `id` 1 is standard time, 2 daylight time, each with
/// a bias of its own more, 0 a zone without them; anything else is a failure.
#[cfg(any(windows, test))]
fn offset_of_bias(id: u32, bias: i32, standard: i32, daylight: i32) -> Option<i64> {
    let more = match id {
        0 => 0,
        1 => standard,
        2 => daylight,
        _ => return None,
    };
    Some(-(i64::from(bias) + i64::from(more)) * 60)
}

/// The seconds of `+hhmm` or `-hhmm`.
#[cfg(any(test, not(any(windows, target_arch = "wasm32"))))]
fn offset_of(text: &str) -> Option<i64> {
    let (sign, digits) = match text.split_at_checked(1)? {
        ("+", rest) => (1, rest),
        ("-", rest) => (-1, rest),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i64 = digits.parse().ok()?;
    Some(sign * (n / 100 * 3600 + n % 100 * 60))
}

impl AgentSession {
    /// Starts the session's clock at the host's time: the lines it says.
    /// From here on the clock follows the host's.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_host_clock(&mut self) -> Vec<String> {
        self.host_clock = true;
        self.world_mut().set_utc_offset(zone_offset());
        self.start_clock(local_now())
    }

    /// The host's zone is `seconds` ahead of UTC, beside the local time it gives.
    pub fn set_utc_offset(&mut self, seconds: i64) {
        self.world_mut().set_utc_offset(seconds);
    }

    /// The time now is `now`, for a session that was given a clock; one
    /// without stays so.
    pub fn set_time(&mut self, now: i64) {
        if self.world().clock.now.is_some() {
            self.world_mut().set_time(now);
        }
    }

    /// The host's time now, for a session whose clock follows it.
    pub(crate) fn host_now(&self) -> Option<i64> {
        #[cfg(not(target_arch = "wasm32"))]
        return self.host_clock.then(local_now);
        #[cfg(target_arch = "wasm32")]
        None
    }

    /// Moves a following clock to the host's time, before a command.
    pub(crate) fn follow_clock(&mut self) {
        if let Some(now) = self.host_now() {
            self.set_time(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zone_is_read_as_date_writes_it() {
        assert_eq!(offset_of("+0230"), Some(9000));
        assert_eq!(offset_of("-0500"), Some(-18000));
        assert_eq!(offset_of("UTC"), None);
    }

    #[test]
    fn the_zone_is_read_as_windows_gives_it() {
        // Los Angeles: 480 minutes behind, an hour of it back in summer
        assert_eq!(offset_of_bias(1, 480, 0, -60), Some(-28800));
        assert_eq!(offset_of_bias(2, 480, 0, -60), Some(-25200));
        // Kiritimati has no summer time: the other biases do not count
        assert_eq!(offset_of_bias(0, -840, 0, -60), Some(50400));
        assert_eq!(offset_of_bias(u32::MAX, 480, 0, -60), None);
    }

    #[test]
    fn only_a_session_of_the_host_clock_follows_it() {
        let at = |s: &AgentSession| s.world().clock.now;
        let mut none = AgentSession::new(3).unwrap();
        none.step(nethacked_sim::ActionAst::Wait).unwrap();
        assert_eq!(at(&none), None);
        none.set_time(100);
        assert_eq!(at(&none), None);
        let mut given = AgentSession::new(3).unwrap();
        given.start_clock(100);
        given.step(nethacked_sim::ActionAst::Wait).unwrap();
        assert_eq!(at(&given), Some(100));
        let mut host = AgentSession::new(3).unwrap();
        host.start_host_clock();
        host.set_time(100);
        host.command(crate::Command::Wait, &[]);
        assert!(at(&host) > Some(100));
    }
}
