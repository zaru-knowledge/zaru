// SPDX-License-Identifier: AGPL-3.0-only

//! Accepting connections without the peer address (E0.4; threat model S-9).
//!
//! [`PrivateListener`] is the only place in the services workspace that
//! accepts a connection. It drops the peer address at once and hands axum
//! [`NoPeer`] in its place, so nothing above it (handlers, middleware,
//! `ConnectInfo`) can learn where a connection comes from. Clippy refuses
//! every other way to accept a connection or read a peer address
//! (`services/clippy.toml`).
//!
//! It also bounds what one client can hold:
//!
//! - **Idle timeout.** A connection on which nothing is read or written for
//!   [`Limits::idle_timeout`] fails with `TimedOut`, and hyper closes it.
//!   This covers a client that opens a connection and sends nothing, sends
//!   a request head slowly with long pauses (slow-loris), or keeps an idle
//!   connection open. A handler must answer within this time.
//! - **Connection cap.** At most [`Limits::max_connections`] connections are
//!   open at once; the next is accepted only when one closes.
//!
//! The values are owner question E0.4-3 (`docs/owner-queue.md`).

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{Instant, Sleep};

/// Limits on the connections one listener holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Close a connection after this long with no bytes read or written.
    pub idle_timeout: Duration,
    /// Most connections open at once on the listener.
    pub max_connections: usize,
}

impl Default for Limits {
    /// 30 seconds idle, 1024 connections (owner question E0.4-3).
    fn default() -> Self {
        Self {
            idle_timeout: Duration::from_secs(30),
            max_connections: 1024,
        }
    }
}

/// Stands for the peer address, which is never kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPeer;

/// A TCP listener that drops the peer address and applies [`Limits`].
pub struct PrivateListener {
    inner: TcpListener,
    permits: Arc<Semaphore>,
    idle_timeout: Duration,
}

impl PrivateListener {
    /// Wrap a bound listener.
    pub fn new(inner: TcpListener, limits: Limits) -> Self {
        Self {
            inner,
            permits: Arc::new(Semaphore::new(limits.max_connections.max(1))),
            idle_timeout: limits.idle_timeout,
        }
    }
}

// Audited spot (log/tests/structure.rs): the one accept call in the
// services workspace. The peer address is dropped here and never returned.
#[allow(clippy::disallowed_methods)]
async fn accept_dropping_peer(listener: &mut TcpListener) -> TcpStream {
    // axum's accept retries on errors (with a pause), so it always returns
    // a connection.
    let (stream, _peer) = axum::serve::Listener::accept(listener).await;
    stream
}

impl axum::serve::Listener for PrivateListener {
    type Io = IdleTimeoutIo;
    type Addr = NoPeer;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        // The semaphore is never closed, so acquiring only waits.
        let permit = match self.permits.clone().acquire_owned().await {
            Ok(p) => p,
            Err(_) => std::future::pending().await,
        };
        let stream = accept_dropping_peer(&mut self.inner).await;
        (
            IdleTimeoutIo::new(stream, self.idle_timeout, permit),
            NoPeer,
        )
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(NoPeer)
    }
}

/// A connection that fails with `TimedOut` after a time with no bytes read
/// or written, and frees its place under the connection cap when dropped.
pub struct IdleTimeoutIo {
    stream: TcpStream,
    idle_timeout: Duration,
    deadline: Pin<Box<Sleep>>,
    _permit: OwnedSemaphorePermit,
}

impl IdleTimeoutIo {
    fn new(stream: TcpStream, idle_timeout: Duration, permit: OwnedSemaphorePermit) -> Self {
        Self {
            stream,
            idle_timeout,
            deadline: Box::pin(tokio::time::sleep(idle_timeout)),
            _permit: permit,
        }
    }

    fn progress(&mut self) {
        let next = Instant::now() + self.idle_timeout;
        self.deadline.as_mut().reset(next);
    }

    /// Called when the stream is not ready: `TimedOut` once the deadline
    /// has passed, else pending (the deadline wakes the task).
    fn expired<T>(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<T>> {
        match self.deadline.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(Err(io::Error::from(io::ErrorKind::TimedOut))),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl AsyncRead for IdleTimeoutIo {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let before = buf.filled().len();
        match Pin::new(&mut this.stream).poll_read(cx, buf) {
            Poll::Ready(result) => {
                if buf.filled().len() > before {
                    this.progress();
                }
                Poll::Ready(result)
            }
            Poll::Pending => this.expired(cx),
        }
    }
}

impl AsyncWrite for IdleTimeoutIo {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        match Pin::new(&mut this.stream).poll_write(cx, data) {
            Poll::Ready(result) => {
                if matches!(result, Ok(n) if n > 0) {
                    this.progress();
                }
                Poll::Ready(result)
            }
            Poll::Pending => this.expired(cx),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        match Pin::new(&mut this.stream).poll_flush(cx) {
            Poll::Ready(result) => Poll::Ready(result),
            Poll::Pending => this.expired(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        match Pin::new(&mut this.stream).poll_shutdown(cx) {
            Poll::Ready(result) => Poll::Ready(result),
            Poll::Pending => this.expired(cx),
        }
    }
}
