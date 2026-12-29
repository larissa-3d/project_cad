//! The server's side: a question put to the running application, and its answer.

use std::io::{BufReader, ErrorKind};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::Stream;
use interprocess::local_socket::prelude::*;
use larissa_mcp::{Answer, NoAnswer, Question, Refusal, RunningApplication, Unanswered};

use super::Address;
use super::lines::{self, Broken, NotSaid};

/// How often a command under way is asked whether it is still wanted.
const STILL_WANTED: Duration = Duration::from_millis(50);

/// What is open is told by a thread that waits for nothing, and a command
/// called off is answered by it too.
const FOR_AN_ANSWER_AT_MOST: Duration = Duration::from_secs(5);

/// Connects when first asked, keeps its conversation, and begins another when
/// the application went away.
pub struct TheApplication {
    address: Address,
    waits_at_most: Duration,
    talking: Option<Conversation>,
}

/// A thread reads what the application says, so that a command can be called
/// off while its answer is waited for.
struct Conversation {
    stream: Arc<Stream>,
    answers: Receiver<Result<Answer, Broken>>,
    longest_message: usize,
    waits_at_most: Duration,
    /// How many times what is open was asked and no longer waited for: that
    /// many answers come before the next one.
    no_longer_awaited: usize,
}

impl TheApplication {
    pub fn at(address: &Address) -> Self {
        Self {
            address: address.clone(),
            waits_at_most: FOR_AN_ANSWER_AT_MOST,
            talking: None,
        }
    }

    /// How long the answer to [`Question::Open`] is waited for, and the one to
    /// a [`Question::Do`] once it is called off: 5 seconds unless this is
    /// called. A command that is still wanted is waited for to its end, which
    /// the application bounds itself.
    pub fn waiting_at_most(self, at_most: Duration) -> Self {
        Self {
            waits_at_most: at_most,
            ..self
        }
    }
}

impl RunningApplication for TheApplication {
    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer> {
        if let Some(mut kept) = self.talking.take() {
            let answered = kept.ask(question, called_off);
            // The one it was kept with may be closed and another be there since.
            // Being asked what is open is done again with no harm.
            let is_another_to_be_asked =
                answered == Err(NoAnswer::Gone) && matches!(question, Question::Open { .. });
            if !is_another_to_be_asked {
                return self.keeping(kept, answered);
            }
        }
        let begun = Conversation::begin(&self.address, self.waits_at_most);
        let mut begun = begun.ok_or(NoAnswer::NotRunning)?;
        let answered = begun.ask(question, called_off);
        self.keeping(begun, answered)
    }
}

impl TheApplication {
    /// One given up may still be answered, and that answer would be taken for
    /// the next: it is over. The application takes the next one for another
    /// server, so what is only called off keeps the one there is.
    fn keeping(
        &mut self,
        conversation: Conversation,
        answered: Result<Answer, NoAnswer>,
    ) -> Result<Answer, NoAnswer> {
        self.talking = matches!(answered, Ok(_) | Err(NoAnswer::CalledOff)).then_some(conversation);
        answered
    }
}

impl Conversation {
    /// Nothing when nobody listens there, whatever the system says of it.
    fn begin(address: &Address, waits_at_most: Duration) -> Option<Self> {
        let stream = Arc::new(Stream::connect(address.name().ok()?).ok()?);
        // A pipe has no such limit, and does without.
        let _ = stream.set_send_timeout(Some(waits_at_most));
        let (sender, answers) = mpsc::channel();
        let (read, longest_message) = (stream.clone(), address.longest_message);
        thread::Builder::new()
            .spawn(move || {
                let mut said = BufReader::new(&*read);
                loop {
                    let answer = lines::next(&mut said, longest_message);
                    let is_the_last = answer.is_err();
                    if sender.send(answer).is_err() || is_the_last {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            stream,
            answers,
            longest_message,
            waits_at_most,
            no_longer_awaited: 0,
        })
    }

    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer> {
        match lines::said(&self.stream, question, self.longest_message) {
            Ok(()) => {}
            Err(NotSaid::TooLong | NotSaid::Unwritable) => {
                return Ok(Refusal::from(Unanswered::QuestionTooLong).into());
            }
            Err(NotSaid::Broken(ErrorKind::WouldBlock | ErrorKind::TimedOut)) => {
                return Err(NoAnswer::Silent);
            }
            Err(NotSaid::Broken(_)) => return Err(NoAnswer::Gone),
        }
        let is_a_command = matches!(question, Question::Do { .. });
        let mut waits_since = (!is_a_command).then(Instant::now);
        let mut is_wanted = true;
        loop {
            match self.answers.recv_timeout(STILL_WANTED) {
                Ok(Ok(Answer::Open { .. })) if self.no_longer_awaited > 0 => {
                    self.no_longer_awaited -= 1;
                }
                Ok(Ok(answer)) => return Ok(answer),
                Ok(Err(Broken::Unreadable)) => return Err(NoAnswer::Unreadable),
                Ok(Err(Broken::Gone)) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(NoAnswer::Gone);
                }
                Err(RecvTimeoutError::Timeout) if is_wanted && called_off() => {
                    if !is_a_command {
                        self.no_longer_awaited += 1;
                        return Err(NoAnswer::CalledOff);
                    }
                    is_wanted = false;
                    waits_since = Some(Instant::now());
                    // Unsaid, the application is gone, which the answer tells.
                    let _ = lines::said(&self.stream, &Question::CallOff, self.longest_message);
                }
                Err(RecvTimeoutError::Timeout) => {
                    if waits_since.is_some_and(|since| since.elapsed() >= self.waits_at_most) {
                        return Err(NoAnswer::Silent);
                    }
                }
            }
        }
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        lines::end(&self.stream);
    }
}
