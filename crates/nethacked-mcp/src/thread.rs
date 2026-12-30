//! The thread that owns the games: a session is `!Send`, so they are made and stay there.
//! Both transports send it their lines, so two calls for one game run one after the other.

use std::sync::mpsc;
use std::thread::JoinHandle;

use serde_json::Value;
use tokio::sync::oneshot;

use crate::protocol::handle;
use crate::server::{Config, Games};

enum Job {
    Line(Result<String, ()>, oneshot::Sender<Option<Value>>),
    Stop,
}

/// Sends lines to the games' thread.
#[derive(Clone)]
pub(crate) struct Lines(mpsc::Sender<Job>);

impl Lines {
    /// Sends `line`; the reply comes on the receiver. `None` when the thread has ended.
    pub(crate) fn send(
        &self,
        line: Result<String, ()>,
    ) -> Option<oneshot::Receiver<Option<Value>>> {
        let (reply, answer) = oneshot::channel();
        self.0.send(Job::Line(line, reply)).ok()?;
        Some(answer)
    }
}

pub(crate) struct GamesThread {
    pub(crate) lines: Lines,
    thread: JoinHandle<()>,
}

impl GamesThread {
    pub(crate) fn start(config: Config) -> Result<Self, String> {
        let (jobs, taken) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel::<Result<(), String>>();
        let serve = move || {
            let mut games = match Games::new(config) {
                Ok(games) => games,
                Err(e) => {
                    let _ = ready.send(Err(e));
                    return;
                }
            };
            let _ = ready.send(Ok(()));
            while let Ok(Job::Line(line, reply)) = taken.recv() {
                let line = line.as_deref().map_err(|_| ());
                let _ = reply.send(handle(&mut games, line));
            }
            // dropping the games writes those whose files are behind
        };
        let thread = std::thread::Builder::new()
            .name("nethacked-mcp-games".to_string())
            .spawn(serve)
            .map_err(|e| format!("failed to start the games' thread: {e}"))?;
        let ended = |_| "the games' thread ended".to_string();
        started.recv().map_err(ended)??;
        Ok(Self {
            lines: Lines(jobs),
            thread,
        })
    }

    /// Ends the thread after the lines sent before, and waits until its games are written.
    pub(crate) fn stop(self) {
        let _ = self.lines.0.send(Job::Stop);
        let _ = self.thread.join();
    }
}
