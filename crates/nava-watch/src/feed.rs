//! The thread that plays the recordings again and sends what they come to.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use nava_agent::scene::SceneTracker;
use nava_mcp::{newest_recording, Packs, Watched};
use nava_types::Locale;

use crate::frame::Frame;

/// How often a game is looked at for more.
const LOOK: Duration = Duration::from_millis(200);

/// A game not played for so long is shown from its beginning.
const FRESH: Duration = Duration::from_secs(600);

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
    /// The one played last in this directory of games, and a newer one when it comes.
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

    /// Shows the recording `file` until another is to be shown.
    fn show(&self, file: &Path, which: &Which, packs: &Packs) -> Result<(), Gone> {
        let (mut game, first) = match Watched::open(file, packs) {
            Ok(opened) => opened,
            Err(why) => {
                self.tell(Told::Failed(why))?;
                return self.wait_for_another(file, which);
            }
        };
        let mut scenes = SceneTracker::new();
        let locale = game.session().view().locale();
        let live = fresh(file);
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
                    if another(file, which).is_some() {
                        return Ok(());
                    }
                }
                Err(why) => {
                    self.tell(Told::Failed(why))?;
                    return self.wait_for_another(file, which);
                }
            }
        }
    }

    fn wait_for_another(&self, file: &Path, which: &Which) -> Result<(), Gone> {
        while another(file, which).is_none() {
            self.tell(Told::Caught)?;
            std::thread::sleep(LOOK);
        }
        Ok(())
    }

    fn run(&self, which: &Which, packs: &Packs) -> Result<(), Gone> {
        loop {
            let file = match which {
                Which::File(file) => Some(file.clone()),
                Which::Newest(dir) => newest_recording(dir),
            };
            match file {
                Some(file) => self.show(&file, which, packs)?,
                None => {
                    self.tell(Told::Caught)?;
                    std::thread::sleep(LOOK);
                }
            }
        }
    }
}

/// Whether the recording was written lately: the game is still played.
fn fresh(file: &Path) -> bool {
    let written = file.metadata().and_then(|m| m.modified()).ok();
    written.is_some_and(|at| at.elapsed().map_or(true, |since| since < FRESH))
}

/// The game to show in place of `file`.
fn another(file: &Path, which: &Which) -> Option<PathBuf> {
    let Which::Newest(dir) = which else {
        return None;
    };
    newest_recording(dir).filter(|newest| newest != file)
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
