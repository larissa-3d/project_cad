//! What the shell hears of the models at work beside it: what a server asks of
//! the part on the screen, and when it is no more. One server is one
//! conversation, which has a number of its own.

use larissa_mcp::{Answer, Question};

pub struct Heard {
    pub server: u64,
    pub said: Said,
}

pub enum Said {
    /// [`Question::Open`] or [`Question::Do`].
    Asked(Question, Reply),
    /// The `Do` not answered yet is no longer wanted.
    CalledOff,
    /// That server is no more, whatever it still waits for.
    Gone,
}

/// The way back to the server that asked. It never waits for that server, and
/// with nobody left to hear, nothing happens.
pub struct Reply(Box<dyn FnOnce(Answer) + Send>);

impl Reply {
    pub fn by(way: impl FnOnce(Answer) + Send + 'static) -> Self {
        Self(Box::new(way))
    }

    pub fn with(self, answer: Answer) {
        (self.0)(answer);
    }
}
