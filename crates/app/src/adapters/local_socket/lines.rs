//! One line of JSON a message, both ways, and the end of a conversation.

use std::io::{self, BufRead, BufReader, Read, Write};

use interprocess::local_socket::Stream;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(super) type Lines<'a> = BufReader<&'a Stream>;

/// What came instead of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Broken {
    /// The other side is no more, in the middle of a line maybe.
    Gone,
    /// A whole line in words nobody here reads, or one too long.
    Unreadable,
}

/// Why a message was not said. Of the first two the other side heard nothing.
#[derive(Debug)]
pub(super) enum NotSaid {
    TooLong,
    Unwritable,
    Broken(io::ErrorKind),
}

/// Says a message on a line of `longest` bytes at most.
pub(super) fn said(
    stream: &Stream,
    message: &impl Serialize,
    longest: usize,
) -> Result<(), NotSaid> {
    let mut line = Line {
        written: Vec::new(),
        left: longest.saturating_sub(1),
    };
    serde_json::to_writer(&mut line, message).map_err(|error| match error.is_io() {
        true => NotSaid::TooLong,
        false => NotSaid::Unwritable,
    })?;
    line.written.push(b'\n');
    let mut to = stream;
    to.write_all(&line.written)
        .and_then(|()| to.flush())
        .map_err(|error| NotSaid::Broken(error.kind()))
}

/// A line being written, which takes no more once it is too long.
struct Line {
    written: Vec<u8>,
    left: usize,
}

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let left = self.left.checked_sub(bytes.len());
        self.left = left.ok_or(io::ErrorKind::FileTooLarge)?;
        self.written.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Hears the next message, on a line of `longest` bytes at most.
pub(super) fn next<T: DeserializeOwned>(
    lines: &mut Lines<'_>,
    longest: usize,
) -> Result<T, Broken> {
    let mut line = Vec::new();
    let mut to_the_longest = lines.take(longest as u64);
    match to_the_longest.read_until(b'\n', &mut line) {
        Ok(_) if line.last() == Some(&b'\n') => {
            serde_json::from_slice(&line).map_err(|_| Broken::Unreadable)
        }
        Ok(_) if line.len() == longest => Err(Broken::Unreadable),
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
