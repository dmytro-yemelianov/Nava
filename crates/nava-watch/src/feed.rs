//! The thread that plays the recordings again and sends what they come to.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use nava_agent::scene::SceneTracker;
use nava_mcp::{recordings, Packs, Watched};
use nava_types::Locale;

use crate::frame::Frame;

/// How often a game is looked at for more.
const LOOK: Duration = Duration::from_millis(200);

/// A game not played for so long is shown from its beginning.
const FRESH: Duration = Duration::from_secs(600);

/// A game not played for so long gives the window to another that is.
const IDLE: Duration = Duration::from_secs(120);

pub enum Told {
    /// Another game begins: its language, and whether it is played just now.
    Begin {
        locale: Locale,
        live: bool,
    },
    Frame(Box<Frame>),
    /// All that is written by now was sent.
    Caught,
    /// The game cannot be shown further.
    Failed(String),
}

/// Which game to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Which {
    File(PathBuf),
    /// The one played last in this directory of games, and each new one when it comes.
    Newest(PathBuf),
}

/// The one who listens is gone.
struct Gone;

struct Feed<F> {
    out: Sender<Told>,
    wake: F,
}

impl<F: Fn()> Feed<F> {
    fn tell(&self, told: Told) -> Result<(), Gone> {
        self.out.send(told).map_err(|_| Gone)?;
        (self.wake)();
        Ok(())
    }

    /// Shows the recording `now.file` until another is to be shown, and tells which.
    fn show(&self, now: &Choice, which: &Which, packs: &Packs) -> Result<Choice, Gone> {
        let (mut game, first) = match Watched::open(&now.file, packs) {
            Ok(opened) => opened,
            Err(why) => {
                self.tell(Told::Failed(why))?;
                return self.wait_for_another(now, which);
            }
        };
        let mut scenes = SceneTracker::new();
        let locale = game.session().view().locale();
        let live = written_within(&now.file, FRESH);
        self.tell(Told::Begin { locale, live })?;
        let start = Frame::of(game.session(), &mut scenes, None, Some(&first));
        self.tell(Told::Frame(Box::new(start)))?;
        loop {
            match game.next() {
                Ok(Some((call, turn))) => {
                    let seen = Some(&call);
                    let frame = Frame::of(game.session(), &mut scenes, seen, turn.as_ref());
                    self.tell(Told::Frame(Box::new(frame)))?;
                }
                Ok(None) => {
                    self.tell(Told::Caught)?;
                    std::thread::sleep(LOOK);
                    if let Some(next) = another(now, which) {
                        return Ok(next);
                    }
                }
                Err(why) => {
                    self.tell(Told::Failed(why))?;
                    return self.wait_for_another(now, which);
                }
            }
        }
    }

    fn wait_for_another(&self, now: &Choice, which: &Which) -> Result<Choice, Gone> {
        loop {
            if let Some(next) = another(now, which) {
                return Ok(next);
            }
            self.tell(Told::Caught)?;
            std::thread::sleep(LOOK);
        }
    }

    /// The game to begin with.
    fn first(&self, which: &Which) -> Result<Choice, Gone> {
        loop {
            let known = match which {
                Which::File(file) => vec![file.clone()],
                Which::Newest(dir) => recordings(dir),
            };
            if let Some(file) = known.first().cloned() {
                return Ok(Choice { file, known });
            }
            self.tell(Told::Caught)?;
            std::thread::sleep(LOOK);
        }
    }

    fn run(&self, which: &Which, packs: &Packs) -> Result<(), Gone> {
        let mut now = self.first(which)?;
        loop {
            now = self.show(&now, which, packs)?;
        }
    }
}

/// The game that is shown, and the recordings there were when it was chosen.
#[derive(Debug, PartialEq, Eq)]
pub struct Choice {
    pub file: PathBuf,
    pub known: Vec<PathBuf>,
}

/// The file that is to be shown in place of `now`, of `all` recordings, the one written last
/// first: one that has come since, or the one played last when `idle`, when `now` is not
/// played any more. So two games played side by side do not take the window from each other.
pub fn successor<'a>(now: &Choice, all: &'a [PathBuf], idle: bool) -> Option<&'a PathBuf> {
    let new = all.iter().find(|file| !now.known.contains(file));
    let played = all.first().filter(|file| idle && **file != now.file);
    new.or(played)
}

/// The game to show in place of `now`.
fn another(now: &Choice, which: &Which) -> Option<Choice> {
    let Which::Newest(dir) = which else {
        return None;
    };
    let known = recordings(dir);
    let idle = !written_within(&now.file, IDLE);
    let file = successor(now, &known, idle)?.clone();
    Some(Choice { file, known })
}

/// Whether the recording was written in the last `time`.
fn written_within(file: &Path, time: Duration) -> bool {
    let written = file.metadata().and_then(|m| m.modified()).ok();
    written.is_some_and(|at| at.elapsed().map_or(true, |since| since < time))
}

/// Starts the thread. `wake` is called after each thing it sends.
pub fn start(which: Which, packs: Packs, wake: impl Fn() + Send + 'static) -> Receiver<Told> {
    let (out, taken) = channel();
    std::thread::spawn(move || {
        // it ends when nobody listens
        let _ = Feed { out, wake }.run(&which, &packs);
    });
    taken
}
