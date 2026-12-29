//! One model at work on one part, where that part is: on the screen of a
//! running application, which is given the command, or in its file, where every
//! command is tried apart, then kept and saved, or dropped whole.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use larissa_part::{Files, Folders, Holder, PartDocument, Picture};

use crate::application::{Application, Given, Made, RunningApplication, ToDo, Unanswered};
use crate::called_off::{CalledOff, OnceLet};
use crate::command::Command;
use crate::held::Held;
use crate::messages::PartOnScreen;
use crate::on_disk::OnDisk;
use crate::pictures::{NothingToDrawWith, Pictures};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::selection::NotSelected;
use untold::Untold;

mod in_the_file;
mod untold;

/// Which model a session is in a file of its own, where nobody else holds
/// anything.
const ALONE: Holder = Holder(0);

/// How many times a command goes from the screen to the file and back, the user
/// opening and closing the part meanwhile, before it is given up.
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
    /// What the model holds on the open part, which goes with the work from the
    /// screen to the file and back.
    held: Option<Held>,
    /// Whether an application had that hold to lay on its screen: it is of that
    /// screen from then on, and is laid on no other.
    laid: bool,
    /// What someone else did to the open part, and the model was not told yet.
    untold: Option<Untold>,
}

/// The part being worked on. Nothing is kept of one on the screen but where its
/// file is: it changes there, and is read again once it is there no more.
enum Open {
    InItsFile(Box<OnDisk>),
    OnTheScreen {
        path: PathBuf,
        mm_per_unit: Option<f64>,
        /// What its file held when the session last worked on it there, until
        /// the application is told.
        known: Option<Vec<u8>>,
    },
}

impl Open {
    fn path(&self) -> &Path {
        match self {
            Self::InItsFile(open) => open.path(),
            Self::OnTheScreen { path, .. } => path,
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
            held: None,
            laid: false,
            untold: None,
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
    /// What the session knows of the part goes with it.
    fn goes_on_the_screen(&mut self, shown: PartOnScreen) {
        let PartOnScreen {
            path, mm_per_unit, ..
        } = shown;
        let was = self.open.take();
        let was = was.filter(|open| self.files.is_same_file(open.path(), &path));
        let known = was.and_then(|open| match open {
            Open::InItsFile(open) => open.known(),
            Open::OnTheScreen { known, .. } => known,
        });
        self.open = Some(Open::OnTheScreen {
            path,
            mm_per_unit,
            known,
        });
    }

    /// Whatever the application answers, it had what the session holds and what
    /// it knows of the part, unless it does not show that part.
    pub(super) fn give(&mut self, path: &Path, command: &Command) -> Result<Given, Refusal> {
        let known = match &self.open {
            Some(Open::OnTheScreen { known, .. }) => known.clone(),
            _ => None,
        };
        let to_do = ToDo {
            command,
            held: self.held.as_ref(),
            laid: self.laid,
            known,
        };
        let answered = self.application.give(path, to_do, &self.called_off);
        if !matches!(answered, Ok(Given::NotDone)) {
            self.laid |= self.held.is_some();
            if let Some(Open::OnTheScreen { known, .. }) = &mut self.open {
                *known = None;
            }
        }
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
        if self.application.is_stopped() {
            self.held = None;
            if !command.only_looks() {
                return Err(Refusal::Stopped);
            }
        }
        if command.is_about_files() {
            return command.carried_out(self);
        }
        for _ in 0..TIMES_TRIED {
            self.take_the_part_on_the_screen()?;
            if let Some(report) = self.done_on_the_screen(&command)? {
                return Ok(report);
            }
            if self.open.is_some() && command.takes_what_is_selected() {
                return Err(NotSelected::NotOnTheScreen.into());
            }
            match command.clone().carried_out(self) {
                Err(Refusal::Unanswered(Unanswered::OpenedMeanwhile)) => {}
                answered => return answered,
            }
        }
        Err(Unanswered::OpenedMeanwhile.into())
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
        if command.changes_the_part() {
            self.refuses_what_is_untold()?;
        }
        let Made { report, file, held } = match self.give(&path, command)? {
            Given::Done(made) => *made,
            Given::TakenBack(said) => {
                self.held = None;
                return Err(Refusal::SaidByTheApplication(said));
            }
            Given::NotDone => return Ok(None),
        };
        self.laid = held.is_some();
        self.held = held;
        let report = self.told_by(command, report);
        if let Some(to) = command.exports() {
            let bytes = file.ok_or(Unanswered::Unreadable)?;
            let lets_write = || self.application.lets_write(&self.called_off);
            let files = OnceLet::over(&self.files, &self.called_off, lets_write);
            let written = files.write(to.path, &bytes);
            written.map_err(|error| files.why(error.into()))?;
        }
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
