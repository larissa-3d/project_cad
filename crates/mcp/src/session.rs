//! One model at work on one part, where that part is: on the screen of a
//! running application, which is given the command, or in its file, where every
//! command is tried apart, then kept and saved, or dropped whole.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use larissa_part::{Files, Folders, Holder, PartDocument, Picture};

use crate::application::{Application, Given, Made, RunningApplication, Unanswered};
use crate::called_off::{CalledOff, OnceLet};
use crate::command::Command;
use crate::messages::PartOnScreen;
use crate::not_again::{NotAgain, RefusedInARow};
use crate::on_disk::OnDisk;
use crate::pictures::{NothingToDrawWith, Pictures, Watched};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::selection::NotSelected;
pub(crate) use known::Known;
use known::Left;

mod in_the_file;
mod known;

/// Which model a session is in a file of its own, where nobody else holds
/// anything.
const ALONE: Holder = Holder(0);

/// How many times a command is done again, the user opening and closing the part
/// meanwhile, or writing its file, before it is given up.
const TIMES_TRIED: usize = 3;

pub struct Session<F> {
    files: F,
    clock: fn() -> DateTime<Utc>,
    folder: Option<PathBuf>,
    open: Option<Open>,
    /// Whether the command being carried out is no longer wanted.
    called_off: CalledOff,
    pictures: Box<dyn Pictures + Send>,
    /// Whether a picture for the library was asked for and not drawn: the next
    /// would not be either, and each part would wait for it.
    cannot_picture: bool,
    application: Application,
    /// Of the open part, wherever it is worked on.
    known: Known,
    /// What was told of the parts worked on before, for as long as the session
    /// lasts.
    left: Vec<Left>,
    /// The holds let go of that no window heard the release of, each with where
    /// its part is on the screen.
    owed: Vec<(PathBuf, Known)>,
    /// In the file alone: a window counts for itself what it refuses.
    refused: RefusedInARow,
}

/// The part being worked on. Nothing is kept of one on the screen but where its
/// file is: it changes there, and is read again once it is there no more.
enum Open {
    InItsFile(Box<OnDisk>),
    OnTheScreen {
        path: PathBuf,
        mm_per_unit: Option<f64>,
    },
}

impl Open {
    fn path(&self) -> &Path {
        match self {
            Self::InItsFile(open) => open.path(),
            Self::OnTheScreen { path, .. } => path,
        }
    }

    fn mm_per_unit(&self) -> Option<f64> {
        match self {
            Self::InItsFile(open) => open.mm_per_unit(),
            Self::OnTheScreen { mm_per_unit, .. } => *mm_per_unit,
        }
    }
}

impl<F: Files> Session<F> {
    /// `folder` is where a part goes when the model names none; nothing when
    /// the platform offers nowhere.
    pub fn new(files: F, clock: fn() -> DateTime<Utc>, folder: Option<PathBuf>) -> Self {
        Self {
            files,
            clock,
            folder,
            open: None,
            called_off: Box::new(|| false),
            pictures: Box::new(NothingToDrawWith),
            cannot_picture: false,
            application: Application::none(),
            known: Known::default(),
            left: Vec::new(),
            owed: Vec::new(),
            refused: RefusedInARow::default(),
        }
    }

    /// The same, with something to draw the part with. Without it, a session
    /// answers as one where there is no graphics processor.
    pub fn with_pictures(self, pictures: impl Pictures + Send + 'static) -> Self {
        Self {
            pictures: Box::new(pictures),
            ..self
        }
    }

    /// The same, `at_work` being locked whenever what draws is at work.
    pub(crate) fn drawing_under(self, at_work: Arc<Mutex<()>>) -> Self {
        Self {
            pictures: Box::new(Watched::new(self.pictures, at_work)),
            ..self
        }
    }

    /// The same, beside the application that may be running, `version` being
    /// the build of this side. Without it, a session works as where none runs.
    pub fn with_application(
        self,
        application: impl RunningApplication + Send + 'static,
        version: &str,
    ) -> Self {
        Self {
            application: Application::asked_by(Box::new(application), version),
            ..self
        }
    }

    /// The part being worked on in its file, as it was last read or saved;
    /// nothing while it is on the screen.
    pub fn document(&self) -> Option<&PartDocument> {
        match &self.open {
            Some(Open::InItsFile(open)) => Some(open.document()),
            _ => None,
        }
    }

    /// Leaves the open part with its picture for the library, when the session
    /// changed it: at another part, and at the end. It stays open.
    pub fn leave(&mut self) {
        let pictured = thumbnail(self.pictures.as_mut(), &mut self.cannot_picture);
        if let Some(Open::InItsFile(open)) = &mut self.open {
            let path = open.path().to_path_buf();
            let application = &mut self.application;
            let lets_write = || application.lets_write_the_part(&self.files, &path, &|| false);
            let is_wanted: CalledOff = Box::new(|| false);
            let files = OnceLet::over(&self.files, &is_wanted, lets_write);
            open.picture_what_changed(&files, (self.clock)(), pictured);
        }
    }
}

impl<F: Files> Session<F> {
    fn goes_on_the_screen(&mut self, shown: PartOnScreen) {
        let PartOnScreen {
            path, mm_per_unit, ..
        } = shown;
        self.open = Some(Open::OnTheScreen { path, mm_per_unit });
    }

    /// Whatever the application answers, its window had what the session holds,
    /// unless it says that it did not.
    fn give(&mut self, path: &Path, command: &Command) -> Result<Given, Refusal> {
        let known = &mut self.known;
        let answered = self
            .application
            .give(path, command, known, &self.called_off);
        let was_taken = !matches!(answered, Ok(Given::NotDone { was_taken: false }));
        known.laid |= was_taken && known.held.is_some();
        answered
    }
}

impl<F: Files + Folders> Session<F> {
    /// Does what is asked, on the screen or in the file, or says why not and
    /// leaves the part, what can be redone and the file as they were.
    pub fn carry_out(&mut self, command: Command) -> Result<Report, Refusal> {
        self.carry_out_unless(|| false, command)
    }

    /// The same, for a command that may be called off meanwhile. One called off
    /// before it is saved is refused, and leaves everything as any refusal does.
    pub fn carry_out_unless(
        &mut self,
        called_off: impl Fn() -> bool + Send + 'static,
        command: Command,
    ) -> Result<Report, Refusal> {
        self.called_off = Box::new(called_off);
        self.is_still_wanted()?;
        self.application.look(&self.called_off)?;
        let given_back = self.gives_back_what_it_owes();
        if self.application.is_stopped() {
            self.known.is_stopped();
            if !command.only_looks() {
                return Err(Refusal::Stopped);
            }
        }
        if command.is_about_files() {
            self.may_change(&command)?;
            return command.carried_out(self);
        }
        given_back?;
        let mut tries = 0;
        loop {
            tries += 1;
            self.take_the_part_on_the_screen()?;
            if let Some(report) = self.done_on_the_screen(&command)? {
                return Ok(report);
            }
            self.is_still_wanted()?;
            if self.open.is_some() && command.takes_what_is_selected() {
                return Err(NotSelected::NotOnTheScreen.into());
            }
            self.may_change(&command)?;
            match command.clone().carried_out(self) {
                Err(
                    Refusal::Unanswered(Unanswered::OpenedMeanwhile) | Refusal::ChangedMeanwhile,
                ) if tries < TIMES_TRIED => {}
                answered => return self.counts(&command, answered),
            }
        }
    }

    /// Refuses a change in the file from then on once too many were refused.
    fn may_change(&self, command: &Command) -> Result<(), Refusal> {
        match self.refused.is_blocked() && !command.only_looks() {
            true => Err(NotAgain::Blocked.into()),
            false => Ok(()),
        }
    }

    /// One refused too many lets go of what is held.
    fn counts(
        &mut self,
        command: &Command,
        answered: Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        if answered.is_ok() {
            self.refused.starts_again_after(command);
        }
        let answered = answered.map_err(|refusal| self.refused.counts(command, refusal));
        if self.refused.is_blocked() {
            self.known.lets_go();
            if let Some(Open::InItsFile(open)) = &mut self.open {
                open.holds(ALONE, None);
            }
        }
        answered
    }

    /// With nothing opened in the session, the part on the screen is the one
    /// worked on, as `open_part` with no path would make it.
    fn take_the_part_on_the_screen(&mut self) -> Result<(), Refusal> {
        if self.open.is_some() {
            return Ok(());
        }
        match self.application.the_part_shown() {
            Ok(shown) => {
                let shown = shown.clone();
                self.goes_on_the_screen(shown);
                Ok(())
            }
            Err(Unanswered::NothingShown) => Err(Unanswered::NothingShown.into()),
            Err(_) => Ok(()),
        }
    }

    fn is_still_wanted(&self) -> Result<(), Refusal> {
        match (self.called_off)() {
            true => Err(Refusal::CalledOff),
            false => Ok(()),
        }
    }

    /// Has the application do it, when it shows the part. Nothing when it does
    /// not, or no longer: the file is worked on then.
    fn done_on_the_screen(&mut self, command: &Command) -> Result<Option<Report>, Refusal> {
        let Some(open) = &self.open else {
            return Ok(None);
        };
        let Some(shown) = self.application.shows(&self.files, open.path()) else {
            return Ok(None);
        };
        let shown = shown.clone();
        let path = shown.path.clone();
        self.goes_on_the_screen(shown);
        self.is_still_wanted()?;
        if let Some(to) = command.exports() {
            to.may_be_written(&self.files, &path)?;
        }
        let Made {
            report,
            file,
            held,
            told,
        } = match self.give(&path, command)? {
            Given::Done(made) => *made,
            Given::RefusedOnce { said, held, told } => {
                self.known.hears(held, told);
                return Err(Refusal::SaidByTheApplication(said));
            }
            Given::NotDone { .. } => return Ok(None),
        };
        if let Some(to) = command.exports() {
            let bytes = file.ok_or(Unanswered::Unreadable)?;
            let lets_write = || self.application.lets_write(&self.called_off);
            let files = OnceLet::over(&self.files, &self.called_off, lets_write);
            let written = files.write(to.path, &bytes);
            written.map_err(|error| files.why(error.into()))?;
        }
        self.known.hears(held, told);
        Ok(Some(report))
    }
}

/// Takes the picture of a part, unless one failed before in the session.
fn thumbnail<'a>(
    pictures: &'a mut dyn Pictures,
    cannot_picture: &'a mut bool,
) -> impl FnOnce(&PartDocument) -> Option<Picture> + 'a {
    move |part| {
        let taken = (!*cannot_picture).then(|| pictures.thumbnail(part));
        *cannot_picture = !matches!(taken, Some(Some(_)));
        taken.flatten()
    }
}
