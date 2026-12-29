//! The server's side: a question put to the running application, and its answer.

use std::io::BufReader;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use interprocess::local_socket::Stream;
use interprocess::local_socket::prelude::*;
use larissa_mcp::{Answer, NoAnswer, Question, RunningApplication};

use super::Address;
use super::lines::{self, Broken};

/// How often a command under way is asked whether it is still wanted.
const STILL_WANTED: Duration = Duration::from_millis(50);

/// Connects when first asked, keeps its conversation, and begins another when
/// the application went away.
pub struct TheApplication {
    address: Address,
    talking: Option<Conversation>,
}

/// A thread reads what the application says, so that a command can be called
/// off while its answer is waited for.
struct Conversation {
    stream: Arc<Stream>,
    answers: Receiver<Result<Answer, Broken>>,
}

impl TheApplication {
    pub fn at(address: &Address) -> Self {
        Self {
            address: address.clone(),
            talking: None,
        }
    }
}

impl RunningApplication for TheApplication {
    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer> {
        if let Some(kept) = self.talking.take() {
            let answered = kept.ask(question, called_off);
            // The one it was kept with may be closed and another be there since.
            // Being asked what is open is done again with no harm.
            let is_another_to_be_asked =
                answered == Err(NoAnswer::Gone) && matches!(question, Question::Open { .. });
            if !is_another_to_be_asked {
                return self.keeping(kept, answered);
            }
        }
        let begun = Conversation::begin(&self.address).ok_or(NoAnswer::NotRunning)?;
        let answered = begun.ask(question, called_off);
        self.keeping(begun, answered)
    }
}

impl TheApplication {
    fn keeping(
        &mut self,
        conversation: Conversation,
        answered: Result<Answer, NoAnswer>,
    ) -> Result<Answer, NoAnswer> {
        self.talking = answered.is_ok().then_some(conversation);
        answered
    }
}

impl Conversation {
    /// Nothing when nobody listens there, whatever the system says of it.
    fn begin(address: &Address) -> Option<Self> {
        let stream = Arc::new(Stream::connect(address.name().ok()?).ok()?);
        let (sender, answers) = mpsc::channel();
        let read = stream.clone();
        thread::Builder::new()
            .spawn(move || {
                let mut said = BufReader::new(&*read);
                loop {
                    let answer = lines::next(&mut said);
                    let is_the_last = answer.is_err();
                    if sender.send(answer).is_err() || is_the_last {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self { stream, answers })
    }

    fn ask(&self, question: &Question, called_off: &dyn Fn() -> bool) -> Result<Answer, NoAnswer> {
        lines::said(&self.stream, question).map_err(|_| NoAnswer::Gone)?;
        let mut may_be_called_off = matches!(question, Question::Do { .. });
        loop {
            match self.answers.recv_timeout(STILL_WANTED) {
                Ok(Ok(answer)) => return Ok(answer),
                Ok(Err(Broken::Unreadable)) => return Err(NoAnswer::Unreadable),
                Ok(Err(Broken::Gone)) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(NoAnswer::Gone);
                }
                Err(RecvTimeoutError::Timeout) if may_be_called_off && called_off() => {
                    may_be_called_off = false;
                    // Unsaid, the application is gone, which the answer tells.
                    let _ = lines::said(&self.stream, &Question::CallOff);
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        lines::end(&self.stream);
    }
}
