//! One line of JSON a message, both ways, and the end of a conversation.

use std::io::{self, BufRead, BufReader, Write};

use interprocess::local_socket::Stream;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(super) type Lines<'a> = BufReader<&'a Stream>;

/// What came instead of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Broken {
    /// The other side is no more, in the middle of a line maybe.
    Gone,
    /// A whole line, in words nobody here reads.
    Unreadable,
}

pub(super) fn said(stream: &Stream, message: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    let mut to = stream;
    to.write_all(&line)?;
    to.flush()
}

pub(super) fn next<T: DeserializeOwned>(lines: &mut Lines<'_>) -> Result<T, Broken> {
    let mut line = Vec::new();
    match lines.read_until(b'\n', &mut line) {
        Ok(_) if line.last() == Some(&b'\n') => {
            serde_json::from_slice(&line).map_err(|_| Broken::Unreadable)
        }
        _ => Err(Broken::Gone),
    }
}

/// Ends the conversation for both sides, a thread waiting for a line included.
#[cfg(unix)]
pub(super) fn end(stream: &Stream) {
    let Stream::UdSocket(socket) = stream;
    // Ended by the other side already, there is nothing to end.
    let _ = socket.inner().shutdown(std::net::Shutdown::Both);
}

/// A pipe ends with its last handle: the one a thread reads from is let go of
/// at the next line, or with the process.
#[cfg(windows)]
pub(super) fn end(_: &Stream) {}
