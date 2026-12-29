//! What stands before the HTTP server: a limit on the connections open at once,
//! and on the time a client has to send a request.
// decided: `axum::serve` sets no timer and takes no stream of ours, so the
// limits are kept by a relay to a listener of the loopback interface.

use std::future::pending;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{copy, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    pub connections: usize,
    /// A connection the server has written nothing to for so long is closed: a
    /// request that does not end, a reply nobody reads, an idle client.
    pub quiet: Duration,
}

pub(super) const LIMITS: Limits = Limits {
    connections: 64,
    quiet: Duration::from_secs(30),
};

/// Relays the connections of `public` to `inner`; those over the limit wait
/// until one ends.
pub(super) async fn serve(public: TcpListener, inner: SocketAddr, limits: Limits) {
    let slots = Arc::new(Semaphore::new(limits.connections));
    while let Ok(slot) = slots.clone().acquire_owned().await {
        match public.accept().await {
            Ok((client, _)) => {
                tokio::spawn(async move {
                    relay(client, inner, limits.quiet).await;
                    drop(slot);
                });
            }
            Err(_) => sleep(Duration::from_millis(100)).await,
        }
    }
}

async fn relay(client: TcpStream, inner: SocketAddr, quiet: Duration) {
    let Ok(server) = TcpStream::connect(inner).await else {
        return;
    };
    let (mut from_client, mut to_client) = client.into_split();
    let (mut from_server, mut to_server) = server.into_split();
    let requests = async {
        let _ = copy(&mut from_client, &mut to_server).await;
        let _ = to_server.shutdown().await;
        // the reply to what was sent is still to come
        pending::<()>().await
    };
    let replies = async {
        let mut buf = [0u8; 4096];
        while let Ok(Ok(n @ 1..)) = timeout(quiet, from_server.read(&mut buf)).await {
            if !matches!(
                timeout(quiet, to_client.write_all(&buf[..n])).await,
                Ok(Ok(()))
            ) {
                break;
            }
        }
    };
    tokio::select! {
        () = requests => {}
        () = replies => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server that answers "ok" to each line it reads in whole, behind a gate.
    async fn gated(limits: Limits) -> SocketAddr {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let inner = server.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = server.accept().await {
                tokio::spawn(async move {
                    let mut byte = [0u8; 1];
                    while let Ok(1) = stream.read(&mut byte).await {
                        if byte[0] == b'\n' && stream.write_all(b"ok").await.is_err() {
                            break;
                        }
                    }
                });
            }
        });
        let public = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = public.local_addr().unwrap();
        tokio::spawn(serve(public, inner, limits));
        at
    }

    /// What the gate sends until it closes, or until `wait` passes.
    async fn read_all(stream: &mut TcpStream, wait: Duration) -> (Vec<u8>, bool) {
        let mut got = Vec::new();
        let closed = timeout(wait, stream.read_to_end(&mut got)).await.is_ok();
        (got, closed)
    }

    const LONG: Duration = Duration::from_secs(10);

    #[tokio::test]
    async fn a_request_that_does_not_end_is_cut_off() {
        let limits = Limits {
            connections: 8,
            quiet: Duration::from_millis(300),
        };
        let at = gated(limits).await;
        let mut whole = TcpStream::connect(at).await.unwrap();
        whole.write_all(b"request\n").await.unwrap();
        let mut part = TcpStream::connect(at).await.unwrap();
        // bytes that trickle in do not put the end off
        for _ in 0..6 {
            let _ = part.write_all(b"x").await;
            sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(read_all(&mut part, LONG).await, (Vec::new(), true));
        assert_eq!(read_all(&mut whole, LONG).await, (b"ok".to_vec(), true));
    }

    #[tokio::test]
    async fn a_connection_over_the_limit_waits_for_a_place() {
        let limits = Limits {
            connections: 1,
            quiet: LONG,
        };
        let at = gated(limits).await;
        let mut first = TcpStream::connect(at).await.unwrap();
        first.write_all(b"one\n").await.unwrap();
        let mut answer = [0u8; 2];
        first.read_exact(&mut answer).await.unwrap();
        let mut second = TcpStream::connect(at).await.unwrap();
        second.write_all(b"two\n").await.unwrap();
        let short = Duration::from_millis(300);
        assert_eq!(read_all(&mut second, short).await, (Vec::new(), false));
        drop(first);
        second.read_exact(&mut answer).await.unwrap();
        assert_eq!(&answer, b"ok");
    }
}
