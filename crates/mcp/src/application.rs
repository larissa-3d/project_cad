//! The application that may be running beside the server: the port it is asked
//! through, and what it last said of its screen.

use std::path::Path;

use larissa_part::Files;

use crate::command::Command;
use crate::held::Held;
use crate::messages::{Answer, PartOnScreen, Question};
use crate::part_told::PartTold;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Known;

/// Carries one question and brings its answer, and decides nothing. `called_off`
/// turns true when the command is no longer wanted: what is open is then waited
/// for no more, and of a command the application is told by
/// [`Question::CallOff`], its answer being waited for a moment more.
pub trait RunningApplication {
    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// No application runs: nothing was given to it.
    NotRunning,
    /// It was asked, and went away without answering.
    Gone,
    /// It answered in words this build does not read.
    Unreadable,
    /// It runs, and did not answer within the time a question is given.
    Silent,
    /// The command was called off before what is open was answered.
    CalledOff,
}

/// What the user is in the middle of, which a command does not cut short.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Busy {
    #[error("dragging something")]
    Dragging,
    #[error("with a shape half drawn")]
    Drawing,
    #[error("typing a value")]
    TypingAValue,
    #[error("in a panel that is open")]
    InAPanel,
    #[error("changing a step already made")]
    ReopeningAStep,
    #[error("looking at the part as it was at an earlier step")]
    AtAnEarlierStep,
    /// One of the system's, which holds the whole window.
    #[error("a dialog is open")]
    InADialog,
}

impl Busy {
    pub const ALL: [Self; 7] = [
        Self::Dragging,
        Self::Drawing,
        Self::TypingAValue,
        Self::InAPanel,
        Self::ReopeningAStep,
        Self::AtAnEarlierStep,
        Self::InADialog,
    ];
}

/// Why the application does not serve, as a model reads it.
#[derive(Debug, thiserror::Error)]
pub enum Unanswered {
    #[error("the application is {theirs}, this server {ours}: restart Claude Code or the other")]
    OtherVersion { ours: String, theirs: String },
    #[error("the application is of another version: restart Claude Code or the application")]
    Unreadable,
    #[error("no answer of the application: it is not known whether that was done, read_part tells")]
    NotKnownToBeDone,
    #[error("the application does not answer: nothing was done, try again in a moment")]
    Silent,
    #[error("the command is too long to be given to the application: ask for less at once")]
    QuestionTooLong,
    #[error("the answer is too long to be given: a change may be done anyway, read_part tells")]
    AnswerTooLong,
    #[error("the answer cannot be written: a change may be done anyway, read_part tells")]
    AnswerNotWritten,
    #[error("the application opens and closes that part: nothing was done, try again")]
    OpenedMeanwhile,
    #[error("the application is not running, and shows no part: give the path of one")]
    NotRunning,
    #[error("the application shows no part on screen: open or create one, or give a path")]
    NothingShown,
    #[error("the part is on the screen at {0} millimetres for 1: leave out mm_per_unit")]
    OtherUnit(f64),
}

/// What the screen showed when it was last asked.
enum Screen {
    NotRunning,
    Empty,
    Shows(PartOnScreen),
}

/// The application as the session knows it: none at all is one never running.
pub(crate) struct Application {
    way: Box<dyn RunningApplication + Send>,
    version: String,
    screen: Screen,
    is_stopped: bool,
}

/// What the application did: its report, the file an export makes, and what the
/// session knows from then on.
pub(crate) struct Made {
    pub report: Report,
    pub file: Option<Vec<u8>>,
    pub held: Option<Held>,
    pub told: PartTold,
}

/// What became of a command given to the application.
pub(crate) enum Given {
    Done(Box<Made>),
    /// Refused in that sentence, which says what changed or why nothing is held
    /// any more.
    RefusedOnce {
        said: String,
        held: Option<Held>,
        told: PartTold,
    },
    /// It was not done, and the file is to be worked on instead. `was_taken`
    /// when a window may have had what the session holds all the same.
    NotDone {
        was_taken: bool,
    },
}

struct NoneBeside;

impl RunningApplication for NoneBeside {
    fn ask(&mut self, _: &Question, _: &dyn Fn() -> bool) -> Result<Answer, NoAnswer> {
        Err(NoAnswer::NotRunning)
    }
}

impl Application {
    pub fn none() -> Self {
        Self::asked_by(Box::new(NoneBeside), "")
    }

    pub fn asked_by(way: Box<dyn RunningApplication + Send>, version: &str) -> Self {
        Self {
            way,
            version: version.to_string(),
            screen: Screen::NotRunning,
            is_stopped: false,
        }
    }

    /// Asks what the screen shows. Once stopped, a model stays so until the
    /// application says otherwise: its going away gives nothing back.
    pub fn look(&mut self, called_off: &dyn Fn() -> bool) -> Result<(), Refusal> {
        let question = Question::Open {
            version: self.version.clone(),
            stopped: self.is_stopped,
        };
        self.screen = Screen::NotRunning;
        match self.way.ask(&question, called_off) {
            Err(NoAnswer::NotRunning | NoAnswer::Gone) => Ok(()),
            Err(NoAnswer::Silent) => Err(Unanswered::Silent.into()),
            Err(NoAnswer::CalledOff) => Err(Refusal::CalledOff),
            Ok(Answer::Open { version, .. }) if version != self.version => {
                Err(Unanswered::OtherVersion {
                    ours: self.version.clone(),
                    theirs: version,
                }
                .into())
            }
            Ok(Answer::Open { part, stopped, .. }) => {
                self.screen = part.map_or(Screen::Empty, Screen::Shows);
                self.is_stopped = stopped;
                Ok(())
            }
            Ok(_) | Err(NoAnswer::Unreadable) => Err(Unanswered::Unreadable.into()),
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.is_stopped
    }

    pub fn the_part_shown(&self) -> Result<&PartOnScreen, Unanswered> {
        match &self.screen {
            Screen::NotRunning => Err(Unanswered::NotRunning),
            Screen::Empty => Err(Unanswered::NothingShown),
            Screen::Shows(part) => Ok(part),
        }
    }

    /// The part shown, when the application runs and shows one.
    pub fn the_part_on_the_screen(&self) -> Option<&PartOnScreen> {
        self.the_part_shown().ok()
    }

    /// The part of that file, when it is the one shown.
    pub fn shows(&self, files: &impl Files, path: &Path) -> Option<&PartOnScreen> {
        self.the_part_shown()
            .ok()
            .filter(|part| files.is_same_file(&part.path, path))
    }

    /// Asked just before anything is written: the user may have stopped the
    /// model while the command computed.
    pub fn lets_write(&mut self, called_off: &dyn Fn() -> bool) -> Result<(), Refusal> {
        self.look(called_off)?;
        match self.is_stopped {
            true => Err(Refusal::Stopped),
            false => Ok(()),
        }
    }

    /// The same for the file of a part, which is left alone from the moment
    /// that part is on the screen.
    pub fn lets_write_the_part(
        &mut self,
        files: &impl Files,
        path: &Path,
        called_off: &dyn Fn() -> bool,
    ) -> Result<(), Refusal> {
        self.lets_write(called_off)?;
        match self.shows(files, path) {
            Some(_) => Err(Unanswered::OpenedMeanwhile.into()),
            None => Ok(()),
        }
    }

    /// Has the command done on the part shown at `path`, saying what the session
    /// knows of it. A change with no answer may have been made: it is neither
    /// said done nor done again.
    pub fn give(
        &mut self,
        path: &Path,
        command: &Command,
        known: &Known,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Given, Refusal> {
        let question = Question::Do {
            path: path.to_path_buf(),
            command: command.clone(),
            held: known.held.clone(),
            laid: known.is_laid_no_more(),
            told: known.told.clone(),
        };
        let may_have_changed = !command.only_looks() && command.exports().is_none();
        match self.way.ask(&question, called_off) {
            Ok(Answer::Done {
                report,
                file,
                held,
                told,
            }) => Ok(Given::Done(Box::new(Made {
                report,
                file,
                held,
                told,
            }))),
            Ok(Answer::RefusedOnce { said, held, told }) => {
                Ok(Given::RefusedOnce { said, held, told })
            }
            Ok(Answer::Refused(said)) => {
                // The user may close the application before it is asked again.
                self.is_stopped |= said == Refusal::Stopped.to_string();
                Err(Refusal::SaidByTheApplication(said))
            }
            Ok(Answer::NotOpen { laid }) => Ok(Given::NotDone { was_taken: laid }),
            Err(NoAnswer::NotRunning) => Ok(Given::NotDone { was_taken: false }),
            Ok(Answer::Open { .. }) | Err(_) if may_have_changed => {
                Err(Unanswered::NotKnownToBeDone.into())
            }
            Err(NoAnswer::Gone) => Ok(Given::NotDone { was_taken: true }),
            Err(NoAnswer::Silent) => Err(Unanswered::Silent.into()),
            Err(NoAnswer::CalledOff) => Err(Refusal::CalledOff),
            Ok(Answer::Open { .. }) | Err(NoAnswer::Unreadable) => {
                Err(Unanswered::Unreadable.into())
            }
        }
    }
}
