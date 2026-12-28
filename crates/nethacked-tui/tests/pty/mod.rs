//! The real terminal client in a pseudo terminal. HOME and XDG_DATA_HOME are a folder of the
//! test: the player's own saves are never touched.

// each test binary uses its own part
#![allow(dead_code)]

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Hup {
    Default,
    Ignored,
}

/// A client in a pseudo terminal.
pub struct Client {
    child: Child,
    writer: Option<File>,
    out: Arc<Mutex<Vec<u8>>>,
    stop: Arc<AtomicBool>,
    reader: Option<JoinHandle<()>>,
}

fn pty() -> Option<(File, OwnedFd)> {
    let (mut master, mut slave) = (0, 0);
    let mut size = libc::winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: openpty fills two descriptors that this function then owns.
    let rc = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::addr_of_mut!(size),
        )
    };
    if rc != 0 {
        return None;
    }
    // A client of another test must not inherit this terminal's master: the
    // terminal would never read as closed.
    for fd in [master, slave] {
        // SAFETY: fcntl on a descriptor that is open.
        unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
    }
    // SAFETY: both descriptors are open and owned by nobody else.
    unsafe { Some((File::from_raw_fd(master), OwnedFd::from_raw_fd(slave))) }
}

impl Client {
    /// `None` where there is no pseudo terminal: the test is skipped.
    pub fn start(dir: &Path, hup: Hup, args: &[&str]) -> Option<Client> {
        Client::start_with(dir, hup, args, false)
    }

    /// With `stderr_on_pty` the client's stderr is the terminal too, as in a
    /// real hangup: there is no pipe to read its message from.
    pub fn start_with(dir: &Path, hup: Hup, args: &[&str], stderr_on_pty: bool) -> Option<Client> {
        // One start at a time: no other fork sees the descriptors before
        // they are close-on-exec.
        static STARTING: Mutex<()> = Mutex::new(());
        let _one = STARTING.lock().unwrap_or_else(|e| e.into_inner());
        let (master, slave) = pty()?;
        let stderr = if stderr_on_pty {
            Stdio::from(slave.try_clone().ok()?)
        } else {
            Stdio::piped()
        };
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nethacked"));
        cmd.args(args)
            .env("HOME", dir)
            .env("XDG_DATA_HOME", dir)
            .env("TERM", "xterm")
            .env_remove("NETHACKED_DEV")
            // noon of 2026-12-15: no full or new moon, no Friday the 13th
            .env("NETHACKED_TIME", "1797336000")
            .stdin(Stdio::from(slave.try_clone().ok()?))
            .stdout(Stdio::from(slave.try_clone().ok()?))
            .stderr(stderr);
        drop(slave);
        // SAFETY: setsid, ioctl and signal are async-signal-safe.
        unsafe {
            cmd.pre_exec(move || {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                let handler = if hup == Hup::Ignored {
                    libc::SIG_IGN
                } else {
                    libc::SIG_DFL
                };
                libc::signal(libc::SIGHUP, handler);
                Ok(())
            });
        }
        let child = cmd.spawn().ok()?;
        let out = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let writer = master.try_clone().ok()?;
        let reader = {
            let (out, stop) = (out.clone(), stop.clone());
            std::thread::spawn(move || drain(master, &out, &stop))
        };
        Some(Client {
            child,
            writer: Some(writer),
            out,
            stop,
            reader: Some(reader),
        })
    }

    pub fn send(&mut self, keys: &str) {
        let w = self.writer.as_mut().expect("terminal open");
        w.write_all(keys.as_bytes()).expect("keys written");
    }

    /// A new game opens with the legend's window (C `com_pager("legacy")`): a space
    /// leaves it.
    pub fn past_book(&mut self) {
        self.wait_for("Book of");
        self.wait_for("--More--");
        self.send(" ");
    }

    /// The legend, then the greeting and C's question about the tutorial (`ask_do_tutorial`),
    /// which a staged game is not asked.
    pub fn past_legend(&mut self) {
        self.past_book();
        self.wait_for("welcome to NetHack!");
        self.send(" ");
        self.wait_for("do a tutorial");
        self.send("n");
    }

    pub fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    /// Forgets what was on the screen, so that the next wait is for new output.
    pub fn clear(&self) {
        self.out.lock().unwrap().clear();
    }

    /// The exit code of a client that ends by itself.
    pub fn exit_code(&mut self) -> Option<i32> {
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    /// Wait until the output holds `text`; panics with the output otherwise.
    pub fn wait_for(&self, text: &str) {
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            if self.screen().contains(text) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let screen = self.screen();
        let tail: String = screen
            .chars()
            .rev()
            .take(1500)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        panic!("no {text:?} in the end of the screen: {tail:?}");
    }

    /// Close the terminal. Returns the exit code and the stderr text, and
    /// asserts that the client ended within two seconds.
    pub fn hang_up(&mut self) -> (Option<i32>, String) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(r) = self.reader.take() {
            r.join().unwrap();
        }
        self.writer = None; // the last descriptor of the master
        let closed = Instant::now();
        let status = loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                break s;
            }
            assert!(
                closed.elapsed() < Duration::from_secs(2),
                "the client did not end within two seconds"
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        let mut err = String::new();
        if let Some(mut e) = self.child.stderr.take() {
            let _ = e.read_to_string(&mut err);
        }
        (status.code(), err)
    }

    /// CPU time used so far, in seconds (from `ps`).
    pub fn cpu_seconds(&self) -> f64 {
        let out = Command::new("ps")
            .args(["-o", "time=", "-p", &self.child.id().to_string()])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        let (min, sec) = text.trim().rsplit_once(':').unwrap_or(("0", "0"));
        let min: f64 = min.rsplit(':').next().unwrap_or("0").parse().unwrap_or(0.0);
        min * 60.0 + sec.parse::<f64>().unwrap_or(0.0)
    }
}

impl Drop for Client {
    /// A client that is still there is stopped by its own PID.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

/// What the terminal gets from the client, until the stop flag.
fn drain(mut master: File, out: &Mutex<Vec<u8>>, stop: &AtomicBool) {
    let mut buf = [0u8; 4096];
    while !stop.load(Ordering::Relaxed) {
        let mut fd = libc::pollfd {
            fd: master.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        if unsafe { libc::poll(&mut fd, 1, 50) } <= 0 {
            continue;
        }
        match master.read(&mut buf) {
            Ok(n) if n > 0 => out.lock().unwrap().extend_from_slice(&buf[..n]),
            _ => return,
        }
    }
}

/// A folder of its own for each test and each way the signal is set.
pub fn test_dir(name: &str, hup: Hup) -> PathBuf {
    let mode = if hup == Hup::Ignored { "ign" } else { "dfl" };
    let dir = std::env::temp_dir().join(format!("nh-hup-{name}-{mode}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn save_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir.join("nethacked/save")) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ned"))
        .collect()
}

/// The turn the one save in `dir` was made on.
pub fn saved_turn(dir: &Path) -> u64 {
    let files = save_files(dir);
    assert_eq!(files.len(), 1, "one save in {dir:?}");
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&files[0]).unwrap()).unwrap();
    json["world"]["scheduler"]["turn"]
        .as_u64()
        .unwrap_or_else(|| panic!("no turn in the save"))
}
