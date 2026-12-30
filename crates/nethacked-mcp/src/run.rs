//! The server as the binary runs it: over the standard streams or over HTTP, until the
//! input ends or the process is told to stop. Either way the open games are written.

use nethacked_agent::netconfig::check_bind;
use nethacked_agent::stdio::serve_lines;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;

use crate::http;
use crate::server::Config;
use crate::thread::GamesThread;

fn runtime() -> Result<Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("failed to start the async runtime: {e}"))
}

/// Until Ctrl-C or, on Unix, SIGTERM.
async fn stopped() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Serves the standard streams.
pub fn run_stdio(config: Config) -> Result<(), String> {
    let games = GamesThread::start(config)?;
    let runtime = runtime()?;
    let lines = games.lines.clone();
    let (ended, end) = oneshot::channel();
    // its own thread: a read of stdin cannot be called off
    std::thread::spawn(move || {
        let served = serve_lines(std::io::stdin().lock(), std::io::stdout(), |line| {
            let answer = lines.send(line.map(String::from))?;
            let reply = answer.blocking_recv().ok()??;
            Some(reply.to_string())
        });
        let _ = ended.send(served.map_err(|e| e.to_string()));
    });
    let served = runtime.block_on(async {
        tokio::select! {
            served = end => served.unwrap_or(Ok(())),
            () = stopped() => Ok(()),
        }
    });
    games.stop();
    served
}

/// Serves `/mcp` on `bind`. Refuses, before it binds, an address beyond loopback when
/// there is no token.
pub fn run_http(bind: &str, config: Config, token: Option<String>) -> Result<(), String> {
    let addrs = check_bind(bind, token.as_deref())?;
    let games = GamesThread::start(config)?;
    let app = http::router(games.lines.clone(), token, bind);
    let served = runtime()?.block_on(async {
        tokio::select! {
            served = http::listen(app, &addrs, bind) => served,
            () = stopped() => Ok(()),
        }
    });
    games.stop();
    served
}
