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
//! - **Request timeout.** From the first byte of a request until the first
//!   byte of its response, at most [`Limits::request_timeout`] may pass;
//!   more bytes do not extend it. This stops a client that trickles a
//!   request one byte at a time, just inside the idle timeout.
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
    /// Longest time from a request's first byte to its response's first
    /// byte, however the bytes arrive.
    pub request_timeout: Duration,
    /// Most connections open at once on the listener.
    pub max_connections: usize,
}

impl Default for Limits {
    /// 30 seconds idle, 60 seconds per request, 1024 connections (owner
    /// question E0.4-3).
    fn default() -> Self {
        Self {
            idle_timeout: Duration::from_secs(30),
            request_timeout: Duration::from_secs(60),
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
    limits: Limits,
}

impl PrivateListener {
    /// Wrap a bound listener.
    pub fn new(inner: TcpListener, limits: Limits) -> Self {
        Self {
            inner,
            permits: Arc::new(Semaphore::new(limits.max_connections.max(1))),
            limits,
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
        (IdleTimeoutIo::new(stream, self.limits, permit), NoPeer)
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(NoPeer)
    }
}

/// A connection that fails with `TimedOut` after a time with no bytes read
/// or written, or when a request takes too long to get its response, and
/// frees its place under the connection cap when dropped.
pub struct IdleTimeoutIo {
    stream: TcpStream,
    limits: Limits,
    idle: Pin<Box<Sleep>>,
    request: Pin<Box<Sleep>>,
    /// A request is in progress: bytes were read and no response byte has
    /// been written since. A new connection starts armed.
    request_armed: bool,
    _permit: OwnedSemaphorePermit,
}

impl IdleTimeoutIo {
    fn new(stream: TcpStream, limits: Limits, permit: OwnedSemaphorePermit) -> Self {
        Self {
            stream,
            limits,
            idle: Box::pin(tokio::time::sleep(limits.idle_timeout)),
            request: Box::pin(tokio::time::sleep(limits.request_timeout)),
            request_armed: true,
            _permit: permit,
        }
    }

    fn read_progress(&mut self) {
        let now = Instant::now();
        self.idle.as_mut().reset(now + self.limits.idle_timeout);
        if !self.request_armed {
            // The first byte of the next request starts its clock; later
            // bytes do not move it.
            self.request
                .as_mut()
                .reset(now + self.limits.request_timeout);
            self.request_armed = true;
        }
    }

    fn write_progress(&mut self) {
        self.idle
            .as_mut()
            .reset(Instant::now() + self.limits.idle_timeout);
        self.request_armed = false;
    }

    /// Called when the stream is not ready: `TimedOut` once a deadline has
    /// passed, else pending (the deadlines wake the task).
    fn expired<T>(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<T>> {
        let idle = self.idle.as_mut().poll(cx).is_ready();
        let request = self.request_armed && self.request.as_mut().poll(cx).is_ready();
        if idle || request {
            Poll::Ready(Err(io::Error::from(io::ErrorKind::TimedOut)))
        } else {
            Poll::Pending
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
                    this.read_progress();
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
                    this.write_progress();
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
