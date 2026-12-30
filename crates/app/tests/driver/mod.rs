//! The application driven with no window. `egui_kittest` builds `CaoApp` from a
//! `CreationContext` of its own, hands it no render state, and steps it frame by
//! frame; what the user would do with a hand is written below as gestures.
//!
//! It takes no picture of the frame (#258), so it has nothing to crop. A capture
//! made some other way is cropped as `docs/render.md` says.

// Every test file that says `mod driver;` compiles this module afresh, and
// uses the handful of gestures it needs. A gesture another file relies on is
// dead code here, which is a fact about the compilation unit rather than about
// the repository.
#![allow(dead_code)]

pub mod step_files;

use std::path::{Path, PathBuf};

use egui::accesskit::Action;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable, by};
use glam::{DVec2, DVec3};
use larissa_app::app::CaoApp;
use larissa_prefs::Locations;

/// The window most tests open on. A size, not a point: `egui` hands a window
/// its size as a vector.
pub const SCREEN: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// On the plane YZ, as a new part shows the three base planes, on the side of
/// XZ the camera stands: where the tests open their sketch, the view a sketch
/// opens on being centred on this click.
pub const ON_THE_YZ_PLANE: DVec3 = DVec3::new(0.0, -70.11, 3.02);

/// Two points of the sketch on YZ, nodes of the grid that pulls them: where
/// the two clicks the tests were first written with laid the ends of a line.
pub const A_POINT_ABOVE_THE_ORIGIN: DVec2 = DVec2::new(-25.0, 87.5);
pub const A_POINT_BELOW_AND_RIGHT: DVec2 = DVec2::new(137.5, -37.5);

/// Where the cursor is left once a line is begun, further along: the node of
/// the grid the pixel it was first written as was pulled onto.
pub const A_POINT_FURTHER_ALONG: DVec2 = DVec2::new(75.0, 37.5);

/// On the segment `draw_a_segment` lays, a few millimetres off its line,
/// within reach of a click that takes it; and where a dimension taken from it
/// is left, above and to the right.
pub const ON_THE_SEGMENT: DVec2 = DVec2::new(59.89, 27.22);
pub const WHERE_ITS_DIMENSION_GOES: DVec2 = DVec2::new(87.39, 65.72);

/// Inside the rectangle drawn from one of the two points above to the other:
/// where the area an extrusion raises is clicked.
pub const INSIDE_THE_RECTANGLE: DVec2 = DVec2::new(62.61, -15.15);

pub type App = Harness<'static, CaoApp>;

/// How high the drawing area was when the fixtures above were tuned, in
/// points: on `SCREEN`, before #725 put icons in the ribbon. A part's, and a
/// sketch's, whose ribbon held a row more.
///
/// A reach of the drawing is counted in pixels and the view frames by height,
/// so the canvas's height is the drawing's scale: when the chrome grows, a
/// fixture a few pixels from what it takes takes something else. The driver
/// holds the canvas rather than the window, and the chrome can change without
/// a fixture moving.
pub const CANVAS_HEIGHT_OF_A_PART: f32 = 522.0;
pub const CANVAS_HEIGHT_OF_A_SKETCH: f32 = 492.0;

/// How far the canvas may sit from the height it is held at, in points.
const HELD_WITHIN: f32 = 0.5;

/// How many times the window is resized before the canvas is taken never to
/// settle. One does while the chrome keeps its height as the window grows; a
/// toolbar that wrapped by height would take more.
const RESIZES_TO_SETTLE: usize = 4;

/// What marks an application whose canvas the driver holds. Kept in the
/// application's own `egui` memory, under an id of the driver's: the harness
/// has nowhere else to carry it.
#[derive(Clone, Copy)]
struct HeldCanvas;

fn held_canvas() -> egui::Id {
    egui::Id::new("the driver holds the canvas")
}

fn holds_the_canvas(app: &App) -> bool {
    app.ctx
        .data(|data| data.get_temp::<HeldCanvas>(held_canvas()).is_some())
}

/// Whether the view draws a part: off the part screen, the largest node that
/// takes a click and carries no name is some other surface than the canvas.
fn a_part_is_drawn(app: &App) -> bool {
    app.state().where_the_view_shows(DVec3::ZERO).is_some()
}

/// The height the canvas is held at in the mode the application is in.
fn held_height(app: &App) -> f32 {
    let drawing_a_sketch = app
        .state()
        .where_the_view_shows_the_sketch_point(DVec2::ZERO)
        .is_some();
    if drawing_a_sketch {
        CANVAS_HEIGHT_OF_A_SKETCH
    } else {
        CANVAS_HEIGHT_OF_A_PART
    }
}

/// Makes the window taller or shorter until the canvas is as high as the
/// fixtures were tuned at. Only for an application opened by `open` or
/// `open_held_with`: one opened on a window it named keeps it, since the
/// window is then what it is testing. Every gesture of this module ends here; a test calls it
/// only after frames it ran itself, and `inside_the_canvas` says so if it
/// forgot.
pub fn hold_the_canvas(app: &mut App) {
    if !holds_the_canvas(app) {
        return;
    }
    for _ in 0..RESIZES_TO_SETTLE {
        let Some(canvas) = drawing_area(app).filter(|_| a_part_is_drawn(app)) else {
            return;
        };
        let short_by = held_height(app) - canvas.height();
        if short_by.abs() <= HELD_WITHIN {
            return;
        }
        let window = app.ctx.content_rect().size();
        app.set_size(window + egui::vec2(0.0, short_by));
        app.run();
    }
    panic!(
        "the canvas never settled {} points high: it is {:?} after the window was resized \
         {RESIZES_TO_SETTLE} times, to {:?}",
        held_height(app),
        drawing_area(app),
        app.ctx.content_rect(),
    );
}

/// The application on the default window, its drawing held at the scale the
/// fixtures were tuned at: see `hold_the_canvas`.
pub fn open(test: &str) -> App {
    open_held_with(test, larissa_prefs::Settings::default())
}

/// The same, with these settings already saved, as a user who had set them
/// before would open it.
pub fn open_held_with(test: &str, settings: larissa_prefs::Settings) -> App {
    let mut app = opened(test, SCREEN, settings);
    app.ctx
        .data_mut(|data| data.insert_temp(held_canvas(), HeldCanvas));
    hold_the_canvas(&mut app);
    app
}

/// The application on a window of this size, left as it is whatever the
/// chrome takes, `SCREEN` included: a test that names its window is testing
/// it — wide enough, say, for the whole ribbon of the sketch to fit, patterns
/// included.
pub fn open_on(test: &str, size: egui::Vec2) -> App {
    open_with(test, size, larissa_prefs::Settings::default())
}

/// The same, with these settings already saved.
pub fn open_with(test: &str, size: egui::Vec2, settings: larissa_prefs::Settings) -> App {
    opened(test, size, settings)
}

/// The application on a window of this size, a place of the window already
/// remembered where the application reads it, as a user who had closed it
/// there would open it. The place is written compact and followed by blank
/// lines, as the application never lays it out, so that one written back over
/// it shows even when it holds the same values.
pub fn open_on_remembering(test: &str, size: egui::Vec2, place: larissa_prefs::WindowPlace) -> App {
    let at = laid_out(test, larissa_prefs::Settings::default());
    let mut seeded = serde_json::to_vec(&place).expect("a window place is plain values");
    seeded.extend_from_slice(b"\n\n");
    std::fs::write(window_place_file(test), seeded).expect("the window's place is written");
    assert_eq!(
        larissa_prefs::WindowPlace::load(&larissa_app::adapters::files::DiskFiles, &at),
        Some(place),
        "the place laid down for the test is one the application would read back",
    );
    launched(at, size)
}

/// A part laid in the parts folder before the application opens, and
/// remembered as opened at `opened_at`.
pub struct RecentPart {
    /// Where it lies: below the parts folder when relative —
    /// `Brides/support.lpart` — and anywhere when absolute.
    pub lies_at: PathBuf,
    pub part: larissa_part::PartDocument,
    pub opened_at: chrono::DateTime<chrono::Utc>,
}

/// The application on the default window, these parts already in its parts
/// folder and among its recent parts, the first given the most recently
/// opened, as a user who had opened them before would find it.
pub fn open_remembering_parts(test: &str, parts: Vec<RecentPart>) -> App {
    open_on_remembering_parts(test, SCREEN, parts)
}

/// The same, on a window of this size.
pub fn open_on_remembering_parts(test: &str, size: egui::Vec2, parts: Vec<RecentPart>) -> App {
    let files = larissa_app::adapters::files::DiskFiles;
    let at = laid_out(test, larissa_prefs::Settings::default());
    let library = larissa_prefs::default_projects_dir(&at);
    let mut recents = larissa_prefs::RecentList::default();
    for recent in parts.iter().rev() {
        let path = library.join(&recent.lies_at);
        std::fs::create_dir_all(path.parent().expect("a folder holds the part"))
            .expect("the part's folder is made");
        recent
            .part
            .put_away(&files, &path, recent.opened_at)
            .expect("the part is written");
        recents.push(path, recent.part.name(), recent.opened_at);
    }
    recents
        .save(&files, &at)
        .expect("the recent parts are written where the application reads them");
    let mut app = launched(at, size);
    app.ctx
        .data_mut(|data| data.insert_temp(held_canvas(), HeldCanvas));
    hold_the_canvas(&mut app);
    app
}

/// The application on the default window, its documents folder laid out by
/// `lay` before it opens, as a user who had put things there would find it.
pub fn open_over_documents(test: &str, lay: impl FnOnce(&std::path::Path)) -> App {
    let at = laid_out(test, larissa_prefs::Settings::default());
    lay(at
        .documents
        .as_deref()
        .expect("the driver gives every run a documents folder"));
    let mut app = launched(at, SCREEN);
    app.ctx
        .data_mut(|data| data.insert_temp(held_canvas(), HeldCanvas));
    hold_the_canvas(&mut app);
    app
}

/// The application opened for `test` once more, on the default window, over
/// everything the last one left behind: what a user who quit would find on
/// starting it again.
pub fn open_again(test: &str) -> App {
    let mut app = launched(locations_of(test), SCREEN);
    app.ctx
        .data_mut(|data| data.insert_temp(held_canvas(), HeldCanvas));
    hold_the_canvas(&mut app);
    app
}

/// Where the application opened for `test` keeps the window's place.
pub fn window_place_file(test: &str) -> PathBuf {
    locations_of(test).config.join("window.json")
}

fn opened(test: &str, size: egui::Vec2, settings: larissa_prefs::Settings) -> App {
    let at = laid_out(test, settings);
    launched(at, size)
}

/// The application on the default window, on its home screen, these profiles
/// already saved, as a user who had made them would open it.
pub fn open_with_profiles(test: &str, profiles: &larissa_prefs::Profiles) -> App {
    launched(laid_out_with(test, profiles), SCREEN)
}

/// The same, the profile written down as in use being `active` whatever
/// `profiles` say — a name no profile carries, as a file edited by hand or
/// written by another version would hold.
pub fn open_with_an_unknown_profile_in_use(
    test: &str,
    profiles: &larissa_prefs::Profiles,
    active: &str,
) -> App {
    let at = laid_out_with(test, profiles);
    let file = at.config.join("settings.json");
    let written = std::fs::read_to_string(&file).expect("the profiles just written");
    let in_use = format!("\"active\": \"{}\"", profiles.active_name());
    assert!(
        written.contains(&in_use),
        "the profiles are not written with {in_use}: {written}",
    );
    let rewritten = written.replacen(&in_use, &format!("\"active\": \"{active}\""), 1);
    std::fs::write(&file, rewritten).expect("the profile in use is written over");
    launched(at, SCREEN)
}

/// The same, the platform's file dialogs played by `dialogs`.
pub fn open_with_profiles_and_dialogs(
    test: &str,
    profiles: &larissa_prefs::Profiles,
    dialogs: &Dialogs,
) -> App {
    launched_with(
        laid_out_with(test, profiles),
        SCREEN,
        Some(dialogs.clone()),
        Published::nothing(),
    )
}

/// Where the file named `named` is laid for `test`: in a folder of the
/// documents of its own, beside no part.
pub fn where_it_is_laid(test: &str, named: &str) -> PathBuf {
    locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
        .join("Imports")
        .join(named)
}

/// Every file and folder below `folder`, as paths relative to it, sorted: what
/// is compared to tell that nothing was written there.
pub fn everything_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in std::fs::read_dir(&current).into_iter().flatten().flatten() {
            let path = entry.path();
            found.push(
                path.strip_prefix(folder)
                    .unwrap_or(&path)
                    .display()
                    .to_string(),
            );
            if path.is_dir() {
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The application on the default window, on its home screen, `text` laid as
/// the file named `named` that the system's open dialog answers with.
pub fn open_to_import(test: &str, named: &str, text: &str) -> App {
    let path = where_it_is_laid(test, named);
    let dialogs = Dialogs::answering(None, Some(path.clone()));
    let at = laid_out(test, larissa_prefs::Settings::default());
    make_the_folder_of(&path);
    std::fs::write(&path, text).expect("the file is laid");
    launched_with(at, SCREEN, Some(dialogs), Published::nothing())
}

/// The application on the default window, started with the path of a file as
/// its argument: the one named `named`, which `lay` writes there before it
/// starts. The canvas is left as it is, as `open_to_import` leaves it, so
/// that the two can be compared.
pub fn open_given(test: &str, named: &str, lay: impl FnOnce(&Path)) -> App {
    open_given_as(test, named, lay, Path::to_path_buf)
}

/// The same, its argument a path relative to the folder the tests run in, as
/// `larissa-3d bracket.step` is typed in a terminal.
pub fn open_given_by_a_relative_path(test: &str, named: &str, lay: impl FnOnce(&Path)) -> App {
    open_given_as(test, named, lay, from_the_current_folder)
}

fn open_given_as(
    test: &str,
    named: &str,
    lay: impl FnOnce(&Path),
    typed: impl FnOnce(&Path) -> PathBuf,
) -> App {
    let path = where_it_is_laid(test, named);
    let at = laid_out(test, larissa_prefs::Settings::default());
    make_the_folder_of(&path);
    lay(&path);
    let given = typed(&path);
    launched_given(at, SCREEN, Some(given), None, Published::nothing())
}

/// The file at `path`, named from the current folder by climbing to the root
/// first.
fn from_the_current_folder(path: &Path) -> PathBuf {
    let here = std::env::current_dir().expect("the tests run in a folder");
    let below_the_root = |path: &Path| -> PathBuf {
        path.components()
            .filter(|part| matches!(part, std::path::Component::Normal(_)))
            .collect()
    };
    let named: PathBuf = (below_the_root(&here).iter().map(|_| ".."))
        .map(PathBuf::from)
        .chain([below_the_root(path)])
        .collect();
    assert!(
        named.is_relative() && named.is_file(),
        "{} does not lead from {} to {}",
        named.display(),
        here.display(),
        path.display()
    );
    named
}

fn make_the_folder_of(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
        .expect("the folder is made");
}

/// The application on the default window, its drawing held as `open` holds
/// it, the releases it asks after played by `published`.
pub fn open_with_releases(test: &str, published: &Published) -> App {
    open_with_profiles_and_releases(test, &larissa_prefs::Profiles::default(), published)
}

/// The same, with these profiles already saved — and with them what the
/// installation keeps beside them, the check for a newer version among it.
pub fn open_with_profiles_and_releases(
    test: &str,
    profiles: &larissa_prefs::Profiles,
    published: &Published,
) -> App {
    let at = laid_out_with(test, profiles);
    held(launched_with(at, SCREEN, None, published.clone()))
}

/// The application opened for `test` once more, over everything the last one
/// left behind — what its last check for a newer version found among it — the
/// releases it asks after played by `published`.
pub fn open_again_with_releases(test: &str, published: &Published) -> App {
    held(launched_with(
        locations_of(test),
        SCREEN,
        None,
        published.clone(),
    ))
}

/// The application on the default window, its last check for a newer version
/// remembered as `check`, as a user whose application had checked then would
/// open it; the releases it asks after played by `published`.
pub fn open_with_releases_remembering(
    test: &str,
    check: &larissa_prefs::VersionCheck,
    published: &Published,
) -> App {
    let files = larissa_app::adapters::files::DiskFiles;
    let at = laid_out(test, larissa_prefs::Settings::default());
    check
        .save(&files, &at)
        .expect("the last check is written where the application reads it");
    assert_eq!(
        larissa_prefs::VersionCheck::load(&files, &at).as_ref(),
        Some(check),
        "the check laid down for the test is one the application would read back",
    );
    held(launched_with(at, SCREEN, None, published.clone()))
}

/// The application, its drawing held as `open` holds it.
fn held(mut app: App) -> App {
    app.ctx
        .data_mut(|data| data.insert_temp(held_canvas(), HeldCanvas));
    hold_the_canvas(&mut app);
    app
}

/// How long a release page holding its answer back waits for its test to let
/// it go, at most: a shell asking on its frame thread would otherwise hold
/// that thread, and the test with it, for ever.
const HELD_BACK_AT_MOST: std::time::Duration = std::time::Duration::from_secs(10);

/// The releases published, as a test plays them: what the application is
/// told when it asks for the latest, how many times it asked, and from which
/// threads. Every launch of the driver is handed one, answering that nothing
/// is published unless its test says otherwise, so that no test ever reaches
/// the network.
#[derive(Clone)]
pub struct Published(std::sync::Arc<PublishedState>);

struct PublishedState {
    answer: Answer,
    asked: std::sync::atomic::AtomicUsize,
    asked_from: std::sync::Mutex<Vec<std::thread::ThreadId>>,
    /// Whether the test has let the answer go, for a page holding it back.
    held_back: Option<(std::sync::Mutex<bool>, std::sync::Condvar)>,
}

enum Answer {
    Nothing,
    Release { version: String, page: String },
    Unanswered,
}

impl Published {
    /// Nothing published, as today: the only release is a pre-release.
    pub fn nothing() -> Self {
        Self::answering(Answer::Nothing, false)
    }

    /// A release tagged `version`, as the tag writes it — `v0.2.0` or
    /// `0.2.0` — its page at `page`.
    pub fn release(version: &str, page: &str) -> Self {
        Self::answering(Self::a_release(version, page), false)
    }

    /// The same release, its answer held back until the test calls
    /// `let_it_answer`, as a slow network holds it: the question stays put
    /// while the application goes on. Held longer than `HELD_BACK_AT_MOST`, it
    /// gives no answer at all.
    pub fn held_back(version: &str, page: &str) -> Self {
        Self::answering(Self::a_release(version, page), true)
    }

    /// No answer at all: the network cut, or an answer that cannot be read.
    pub fn no_answer() -> Self {
        Self::answering(Answer::Unanswered, false)
    }

    /// Lets a page holding its answer back give it.
    pub fn let_it_answer(&self) {
        if let Some((let_go, told)) = &self.0.held_back {
            *let_go
                .lock()
                .expect("no thread panicked holding the answer") = true;
            told.notify_all();
        }
    }

    /// How many times the application has asked for the latest release.
    pub fn asked(&self) -> usize {
        self.0.asked.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// The thread each question came from, in order.
    pub fn asked_from(&self) -> Vec<std::thread::ThreadId> {
        self.0
            .asked_from
            .lock()
            .expect("no thread panicked while asking")
            .clone()
    }

    fn a_release(version: &str, page: &str) -> Answer {
        Answer::Release {
            version: version.to_owned(),
            page: page.to_owned(),
        }
    }

    fn answering(answer: Answer, held_back: bool) -> Self {
        Self(std::sync::Arc::new(PublishedState {
            answer,
            asked: std::sync::atomic::AtomicUsize::new(0),
            asked_from: std::sync::Mutex::new(Vec::new()),
            held_back: held_back.then(|| (std::sync::Mutex::new(false), std::sync::Condvar::new())),
        }))
    }

    /// Whether the test let the answer go in time, waiting for it if this
    /// page holds its answer back.
    fn let_go(&self) -> bool {
        let Some((let_go, told)) = &self.0.held_back else {
            return true;
        };
        let held = let_go
            .lock()
            .expect("no thread panicked holding the answer");
        let (held, _) = told
            .wait_timeout_while(held, HELD_BACK_AT_MOST, |let_go| !*let_go)
            .expect("no thread panicked holding the answer");
        *held
    }
}

impl larissa_app::ports::releases::Releases for Published {
    fn latest(
        &self,
    ) -> Result<Option<larissa_app::ports::releases::Release>, larissa_app::ports::releases::NoAnswer>
    {
        self.0
            .asked_from
            .lock()
            .expect("no thread panicked while asking")
            .push(std::thread::current().id());
        self.0
            .asked
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if !self.let_go() {
            return Err(larissa_app::ports::releases::NoAnswer);
        }
        match &self.0.answer {
            Answer::Nothing => Ok(None),
            Answer::Release { version, page } => Ok(Some(larissa_app::ports::releases::Release {
                version: version.clone(),
                page: page.clone(),
            })),
            Answer::Unanswered => Err(larissa_app::ports::releases::NoAnswer),
        }
    }
}

/// The platform's file dialogs as a test plays them: the save dialog answers
/// what it was given to answer, the open dialog likewise, `None` being a
/// dialog cancelled, and every question asked is kept, in order, as is every
/// name the save dialog suggested.
#[derive(Clone, Default)]
pub struct Dialogs(std::sync::Arc<std::sync::Mutex<Played>>);

#[derive(Default)]
struct Played {
    saving: Option<PathBuf>,
    opening: Option<PathBuf>,
    asked: Vec<Asked>,
    suggested: Vec<String>,
}

/// A question a dialog was asked: which dialog, and the extension it offered
/// to write, or the extensions it offered to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Save(String),
    Open(Vec<String>),
}

impl Dialogs {
    pub fn answering(saving: Option<PathBuf>, opening: Option<PathBuf>) -> Self {
        Self(std::sync::Arc::new(std::sync::Mutex::new(Played {
            saving,
            opening,
            asked: Vec::new(),
            suggested: Vec::new(),
        })))
    }

    /// What the save dialog answers from now on.
    pub fn answer_saving(&self, saving: Option<PathBuf>) {
        self.played().saving = saving;
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.played().asked.clone()
    }

    pub fn suggested(&self) -> Vec<String> {
        self.played().suggested.clone()
    }

    fn played(&self) -> std::sync::MutexGuard<'_, Played> {
        self.0
            .lock()
            .expect("no test thread panicked while a dialog answered")
    }
}

impl larissa_app::ports::file_dialogs::FileDialogs for Dialogs {
    fn save_to(&self, suggested: &str, extension: &str) -> Option<PathBuf> {
        let mut played = self.played();
        played.asked.push(Asked::Save(extension.to_owned()));
        played.suggested.push(suggested.to_owned());
        played.saving.clone()
    }

    fn open_from(&self, extensions: &[&str]) -> Option<PathBuf> {
        let mut played = self.played();
        played.asked.push(Asked::Open(
            extensions.iter().map(|&each| each.to_owned()).collect(),
        ));
        played.opening.clone()
    }
}

/// The profiles the application opened for `test` has written down, as the
/// next start would read them.
pub fn saved_profiles(test: &str) -> larissa_prefs::Profiles {
    larissa_prefs::Profiles::load(
        &larissa_app::adapters::files::DiskFiles,
        &locations_of(test),
    )
}

/// A fresh place for `test` to keep what it writes, these settings already
/// saved in it.
fn laid_out(test: &str, settings: larissa_prefs::Settings) -> Locations {
    let mut profiles = larissa_prefs::Profiles::default();
    *profiles.active_mut() = settings;
    laid_out_with(test, &profiles)
}

/// The same, with these profiles saved rather than the default one alone.
fn laid_out_with(test: &str, profiles: &larissa_prefs::Profiles) -> Locations {
    static OLD_RUNS_SWEPT: std::sync::Once = std::sync::Once::new();
    OLD_RUNS_SWEPT.call_once(sweep_runs_older_than_a_day);
    let root = root_of(test);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("documents")).expect("a place to keep the parts");
    let at = locations_of(test);
    profiles
        .save(&larissa_app::adapters::files::DiskFiles, &at)
        .expect("the settings are written where the app reads them");
    at
}

fn launched(at: Locations, size: egui::Vec2) -> App {
    launched_with(at, size, None, Published::nothing())
}

/// The application launched, its file dialogs played by `dialogs` when there
/// are some, and the releases it asks after by `published`.
fn launched_with(
    at: Locations,
    size: egui::Vec2,
    dialogs: Option<Dialogs>,
    published: Published,
) -> App {
    launched_given(at, size, None, dialogs, published)
}

/// The same, `given` the path of a file as its argument, as `main` hands it
/// on.
fn launched_given(
    at: Locations,
    size: egui::Vec2,
    given: Option<PathBuf>,
    dialogs: Option<Dialogs>,
    published: Published,
) -> App {
    let mut app = Harness::builder()
        .with_size(size)
        // What a refusal names blinks for three seconds, asking for frame
        // after frame all along; kittest's four steps of a quarter second
        // would take that for a screen that never settles.
        .with_max_steps(16)
        .build_eframe(move |cc| {
            assert!(
                cc.wgpu_render_state.is_none(),
                "no renderer was asked for, so these tests run without a GPU adapter",
            );
            cc.egui_ctx.add_plugin(TheMinimumAsked::default());
            cc.egui_ctx.add_plugin(ThePagesOpened::default());
            let app = CaoApp::new(cc, Some(at), given).with_releases(published);
            match dialogs {
                Some(dialogs) => app.with_file_dialogs(dialogs),
                None => app,
            }
        });
    app.run();
    app
}

/// Every minimum inner size the application asked of its native window, in
/// order, read off every frame's output from the very first: a frame that
/// asks once is gone by the time a gesture's frames settle.
#[derive(Default)]
struct TheMinimumAsked(Vec<egui::Vec2>);

impl egui::Plugin for TheMinimumAsked {
    fn debug_name(&self) -> &'static str {
        "the minimum asked of the window"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        let asked = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .into_iter()
            .flat_map(|root| &root.commands)
            .filter_map(|command| match command {
                egui::ViewportCommand::MinInnerSize(size) => Some(*size),
                _ => None,
            });
        self.0.extend(asked);
    }
}

/// Every page the application asked the system to open, in order, read off
/// every frame's output from the very first: the frame a link is let go on is
/// gone by the time the click's frames settle.
#[derive(Default)]
struct ThePagesOpened(Vec<String>);

impl egui::Plugin for ThePagesOpened {
    fn debug_name(&self) -> &'static str {
        "the pages asked to be opened"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        let opened = output
            .platform_output
            .commands
            .iter()
            .filter_map(|command| match command {
                egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                _ => None,
            });
        self.0.extend(opened);
    }
}

/// Every page the application has asked the system to open since it opened,
/// in order.
pub fn the_pages_opened(app: &App) -> Vec<String> {
    app.ctx
        .with_plugin(|opened: &mut ThePagesOpened| opened.0.clone())
        .unwrap_or_default()
}

/// The minimum inner size the application last asked of its native window,
/// `None` while it has asked none.
pub fn the_minimum_size_asked(app: &App) -> Option<egui::Vec2> {
    app.ctx
        .with_plugin(|asked: &mut TheMinimumAsked| asked.0.last().copied())
        .flatten()
}

/// Every minimum inner size the application has asked of its native window
/// since it opened, in order.
pub fn the_minimums_asked(app: &App) -> Vec<egui::Vec2> {
    app.ctx
        .with_plugin(|asked: &mut TheMinimumAsked| asked.0.clone())
        .unwrap_or_default()
}

/// How many times the application has asked its native window for a minimum
/// inner size since it opened.
pub fn how_many_minimums_asked(app: &App) -> usize {
    app.ctx
        .with_plugin(|asked: &mut TheMinimumAsked| asked.0.len())
        .unwrap_or(0)
}

/// Where the application opened for `test` keeps what it writes.
pub fn locations_of(test: &str) -> Locations {
    let root = root_of(test);
    Locations {
        config: root.join("config"),
        data: root.join("data"),
        documents: Some(root.join("documents")),
    }
}

/// The place of `test` in this run's own directory: another process driving
/// the same test, as a second checkout does, never reads nor clears it.
fn root_of(test: &str) -> PathBuf {
    every_run().join(std::process::id().to_string()).join(test)
}

fn every_run() -> PathBuf {
    std::env::temp_dir().join("cao-driver")
}

/// What runs left behind a day ago or more; no run still going is that old.
fn sweep_runs_older_than_a_day() {
    let Ok(runs) = std::fs::read_dir(every_run()) else {
        return;
    };
    for run in runs.flatten() {
        let old = run
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age > std::time::Duration::from_secs(24 * 60 * 60));
        if old {
            let _ = std::fs::remove_dir_all(run.path());
        }
    }
}

/// The settings the application opened for `test` has written down, as the
/// next start would read them.
pub fn saved_settings(test: &str) -> larissa_prefs::Settings {
    larissa_prefs::Profiles::load(
        &larissa_app::adapters::files::DiskFiles,
        &locations_of(test),
    )
    .active()
    .clone()
}

pub fn click(app: &mut App, label: &str) {
    let node = app.get_by_label_contains(label);
    within_reach(label, node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// The one widget whose label is exactly this — for a tool whose name is the
/// start of its own mode group's, as `Ellipse` is of `Ellipses`.
pub fn click_exactly(app: &mut App, label: &str) {
    let node = app.get_by_label(label);
    within_reach(label, node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// Closes the preferences by the cross of their header: the « Fermer » inside
/// the window of that name, never the « Fermer » of a tool's panel, which may
/// stand open beside it.
pub fn close_the_preferences(app: &mut App) {
    {
        let window = app
            .query_all_by_role(egui::accesskit::Role::Window)
            .find(|node| node.accesskit_node().label().as_deref() == Some("Préférences"))
            .unwrap_or_else(|| panic!("the preferences are not open: {:?}", on_screen(app)));
        let cross = window
            .children_recursive()
            .find(|node| {
                let read = node.accesskit_node();
                read.role() == egui::accesskit::Role::Button
                    && read.label().as_deref() == Some("Fermer")
            })
            .unwrap_or_else(|| panic!("the preferences have no « Fermer » in their header"));
        within_reach("Fermer", cross.rect().center(), app.ctx.content_rect());
        cross.click();
    }
    app.run();
    hold_the_canvas(app);
}

/// The ribbon's « Cote » tool, whatever key it is shown with — never the
/// tree's « Cotes » row, which starts with the same word once the open sketch
/// holds a dimension, and which a click by part of the name would take as
/// readily.
pub fn pick_the_dimension_tool(app: &mut App) {
    let node = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|read| read == "Cote" || read.starts_with("Cote ("))
        })
        .unwrap_or_else(|| panic!("no « Cote » tool on screen, showing {:?}", on_screen(app)));
    within_reach("Cote", node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// A widget laid out past the edge of the screen is still in the accessibility
/// tree, enabled and uniquely labelled, but the pointer events a click sends at
/// its centre land on nothing — the gesture passes quietly and the tool never
/// takes. Saying so here is what tells that apart from a button that is broken.
fn within_reach(label: &str, centre: egui::Pos2, screen: egui::Rect) {
    assert!(
        screen.contains(centre),
        "{label} sits at {centre:?}, off the {screen:?} screen, where a click \
         reaches nothing: open the application wider, with `open_on`",
    );
}

/// The drawing area, as the accessibility tree has it: the largest node that
/// takes a click and carries no name. `egui` names every button, field and
/// label; the canvas is the one surface it has nothing to call. A modal's
/// backdrop takes a click and carries no name too, but it covers the whole
/// screen, which the canvas, with the chrome around it, never does.
pub fn canvas(app: &App) -> egui::Rect {
    drawing_area(app).expect("no drawing area on screen: no part is open")
}

/// Whether something of the chrome stands wholly to one side of the view,
/// whatever its height: what a panel down a side owes the drawing. Nothing is
/// aimed with it, so a test may ask this where it may not read the canvas.
pub fn stands_beside_the_view(app: &App, rect: egui::Rect) -> bool {
    let view = canvas(app);
    rect.right() <= view.left() || rect.left() >= view.right()
}

/// Whether something floating over the drawing stands wholly inside the view,
/// none of it under a panel beside it. Nothing is aimed with it, so a test may
/// ask this where it may not read the canvas.
pub fn stands_inside_the_view(app: &App, rect: egui::Rect) -> bool {
    canvas(app).contains_rect(rect)
}

/// How wide the view is: a size, never a place, so nothing can be aimed from
/// it.
pub fn the_view_s_width(app: &App) -> f32 {
    canvas(app).width()
}

fn drawing_area(app: &App) -> Option<egui::Rect> {
    let screen = app.ctx.content_rect();
    app.query_all(
        by().predicate(|node| node.data().supports_action(Action::Click) && node.label().is_none()),
    )
    .map(|node| node.rect())
    .filter(|rect| !rect.contains_rect(screen))
    .max_by(|one, other| one.area().total_cmp(&other.area()))
}

/// The eight corners of the box from `low` to `high`.
pub fn corners_of(low: DVec3, high: DVec3) -> [DVec3; 8] {
    std::array::from_fn(|n| {
        DVec3::new(
            if n & 1 == 0 { low.x } else { high.x },
            if n & 2 == 0 { low.y } else { high.y },
            if n & 4 == 0 { low.z } else { high.z },
        )
    })
}

/// Those of `points` of the world the view does not show.
pub fn out_of_the_view(app: &mut App, points: &[DVec3]) -> Vec<DVec3> {
    hold_the_canvas(app);
    points
        .iter()
        .copied()
        .filter(|&point| {
            !app.state().where_the_view_shows(point).is_some_and(|at| {
                let dot = egui::Rect::from_center_size(at, egui::Vec2::ZERO);
                stands_inside_the_view(app, dot)
            })
        })
        .collect()
}

/// Where a point of the world stands on screen, as the last frame drew it:
/// through the application's own camera and canvas, so that it follows the
/// view wherever the chrome around it puts it. A reach in pixels is added to
/// what this returns, on screen, after the projection.
pub fn world_point_on_screen(app: &App, point: DVec3) -> egui::Pos2 {
    let at = app.state().where_the_view_shows(point).unwrap_or_else(|| {
        panic!(
            "the view shows no {point:?} of the world: no part is drawn yet, \
             or the point stands behind the eye"
        )
    });
    inside_the_canvas(app, at, &format!("{point:?} of the world"))
}

/// The same, from the canvas' own corner: what the chrome around the view does
/// as a part opens is no move of the view.
pub fn where_in_the_view(app: &App, point: DVec3) -> egui::Vec2 {
    world_point_on_screen(app, point) - canvas(app).min
}

/// The same for a point of the plane of the sketch being drawn, given in that
/// sketch's own coordinates.
pub fn sketch_point_on_screen(app: &App, point: DVec2) -> egui::Pos2 {
    let at = app
        .state()
        .where_the_view_shows_the_sketch_point(point)
        .unwrap_or_else(|| {
            panic!(
                "the view shows no {point:?} of a sketch: no sketch is open, \
                 or the point stands behind the eye"
            )
        });
    inside_the_canvas(app, at, &format!("{point:?} of the sketch"))
}

pub fn click_at_world_point(app: &mut App, point: DVec3) {
    hold_the_canvas(app);
    let at = world_point_on_screen(app, point);
    click_at(app, at);
}

/// `click_at_world_point` with these modifiers held, as `click_with` holds
/// them.
pub fn click_at_world_point_with(app: &mut App, point: DVec3, modifiers: egui::Modifiers) {
    hold_the_canvas(app);
    let at = world_point_on_screen(app, point);
    click_with(app, at, modifiers);
}

pub fn click_at_sketch_point(app: &mut App, point: DVec2) {
    hold_the_canvas(app);
    let at = sketch_point_on_screen(app, point);
    click_at(app, at);
}

/// The pointer left over a point of the sketch, as a hand resting there.
pub fn hover_at_sketch_point(app: &mut App, point: DVec2) {
    hold_the_canvas(app);
    let at = sketch_point_on_screen(app, point);
    app.hover_at(at);
    app.run();
}

/// A point of the drawing the view puts outside the canvas would be a click
/// on the chrome, so it is refused here, in the spirit of `within_reach`.
fn inside_the_canvas(app: &App, at: egui::Pos2, what: &str) -> egui::Pos2 {
    let canvas = canvas(app);
    assert!(
        !holds_the_canvas(app) || (canvas.height() - held_height(app)).abs() <= HELD_WITHIN,
        "{what} is read off a canvas {} points high, where the driver holds it at {}: \
         frames run outside the driver's gestures changed the chrome, and a fixture \
         read now is read at another scale. Call `driver::hold_the_canvas` first.",
        canvas.height(),
        held_height(app),
    );
    assert!(
        canvas.contains(at),
        "{what} lands at {at:?}, outside the canvas {canvas:?}, where a click \
         reaches the chrome instead",
    );
    at
}

/// A click at a place of the screen. A test names a point of the drawing
/// instead, through `click_at_sketch_point` or `click_at_world_point`, or a
/// place it read off the frame: `screen_points.rs` refuses one written in
/// numbers.
pub fn click_at(app: &mut App, pos: egui::Pos2) {
    app.hover_at(pos);
    app.run();
    press_and_let_go(
        app,
        pos,
        egui::PointerButton::Primary,
        egui::Modifiers::NONE,
    );
    hold_the_canvas(app);
}

/// A press, and its release at the very next frame. The screen is not left to
/// settle in between: each frame it asks for would hold the press a quarter of
/// a second more, a thread may ask for one at any moment, and past 0.8 s
/// `egui` takes no press for a click.
fn press_and_let_go(
    app: &mut App,
    pos: egui::Pos2,
    button: egui::PointerButton,
    modifiers: egui::Modifiers,
) {
    let event = |pressed: bool| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    };
    app.event(event(true));
    app.step();
    app.event(event(false));
    app.run();
}

pub fn type_into_the_only_field(app: &mut App, text: &str) {
    app.get_by_role(egui::accesskit::Role::TextInput).focus();
    app.run();
    app.event(egui::Event::Text(text.to_owned()));
    app.run();
    hold_the_canvas(app);
}

pub fn press(app: &mut App, key: egui::Key) {
    app.key_press(key);
    app.run();
    hold_the_canvas(app);
}

pub fn on_screen(app: &App) -> Vec<String> {
    app.get_all_by(|_| true)
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

pub fn is_enabled(app: &App, label: &str) -> bool {
    !app.get_by_label_contains(label)
        .accesskit_node()
        .is_disabled()
}

pub fn is_on(app: &App, label: &str) -> bool {
    app.get_by_label_contains(label).accesskit_node().toggled()
        == Some(egui::accesskit::Toggled::True)
}

pub fn shows(app: &App, text: &str) -> bool {
    on_screen(app).iter().any(|label| label.contains(text))
}

/// Types the name beside « Nom : » on the home screen and makes the part: the
/// field the user reads as the new part's name, not the first one drawn — the
/// library's column has a filter of its own since #743. The button is pressed
/// by its whole name and its role: the home screen's help, « Donnez un nom à
/// gauche, puis Créer. », names it too.
pub fn create_a_part(app: &mut App, named: &str) {
    type_beside(app, "Nom :", named);
    let create = app.get(by().role(egui::accesskit::Role::Button).label("Créer ↵"));
    within_reach("Créer ↵", create.rect().center(), app.ctx.content_rect());
    create.click();
    app.run();
    hold_the_canvas(app);
}

/// Where the library's column on the home screen shows a row reading this:
/// below its buttons, and no further right than the widest of them, where the
/// list of recent parts beside it never reaches. The column is on the home
/// screen alone since #726.
pub fn rows_of_the_file_list_reading(app: &App, name: &str) -> Vec<egui::Rect> {
    let header =
        ["+ Dossier", "Renommer", "Supprimer"].map(|button| the_column_s_button(app, button));
    let below = header.iter().map(|at| at.bottom()).fold(f32::MIN, f32::max);
    let column = header.iter().map(|at| at.right()).fold(f32::MIN, f32::max);
    app.query_all_by_label(name)
        .map(|node| node.rect())
        .filter(|at| at.top() >= below && at.right() <= column)
        .collect()
}

/// Where the home screen's recent parts name this part: the smallest text
/// holding its name right of the library's column, no field being typed in —
/// the name itself rather than a line drawn around it.
pub fn the_recent_part_named(app: &App, name: &str) -> egui::Rect {
    among_the_recent_parts(app, name).unwrap_or_else(|| {
        panic!(
            "no recent part on the home screen reads « {name} », showing {:?}",
            on_screen(app),
        )
    })
}

/// The same, `None` when no recent part reads this name.
pub fn among_the_recent_parts(app: &App, name: &str) -> Option<egui::Rect> {
    let column = ["+ Dossier", "Renommer", "Supprimer"]
        .map(|button| the_column_s_button(app, button).right())
        .into_iter()
        .fold(f32::MIN, f32::max);
    app.get_all_by(|node| node.role() != egui::accesskit::Role::TextInput)
        .filter(|node| text_of(node).is_some_and(|text| text.contains(name)))
        .map(|node| node.rect())
        .filter(|at| at.left() >= column)
        .min_by(|one, other| one.area().total_cmp(&other.area()))
}

/// The lines of the recent parts, the top one first: the name each is called
/// by, and where it stands.
pub fn the_recent_lines(app: &App) -> Vec<(String, egui::Rect)> {
    let title = where_it_reads(app, "Pièces récentes")
        .unwrap_or_else(|| panic!("no « Pièces récentes » on screen: {:?}", said(app)));
    let mut lines: Vec<(String, egui::Rect)> = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .map(|button| (button.accesskit_node().label(), button.rect()))
        .filter(|(_, at)| at.left() >= title.left() - 24.0 && at.top() >= title.bottom())
        .map(|(name, at)| (name.unwrap_or_default(), at))
        .collect();
    lines.sort_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()));
    lines
}

/// The names of the recent parts, the last opened first.
pub fn the_names_remembered(app: &App) -> Vec<String> {
    (the_recent_lines(app).into_iter())
        .map(|(name, _)| name)
        .collect()
}

/// Opens a part from the home screen by a click on its name among the recent
/// parts.
pub fn open_the_recent_part(app: &mut App, name: &str) {
    let at = the_recent_part_named(app, name).center();
    click_at(app, at);
}

fn the_column_s_button(app: &App, label: &str) -> egui::Rect {
    app.query_by_label(label)
        .unwrap_or_else(|| {
            panic!(
                "no « {label} » button heads the library's column, showing {:?}",
                on_screen(app),
            )
        })
        .rect()
}

pub fn start_a_sketch(app: &mut App) {
    click(app, "Nouvelle esquisse");
    click_at_world_point(app, ON_THE_YZ_PLANE);
}

pub fn draw_a_segment(app: &mut App) {
    click(app, "Ligne (L)");
    click_at_sketch_point(app, A_POINT_ABOVE_THE_ORIGIN);
    click_at_sketch_point(app, A_POINT_BELOW_AND_RIGHT);
    press(app, egui::Key::Escape);
}

/// Unfolds the history at the bottom of the Part panel, folded there by
/// default since #735, when none of its lines is shown yet. H is the way to it,
/// as it was to the panel it replaced.
pub fn open_the_history(app: &mut App) {
    let shows_none = |app: &App| steps(app).is_empty() && blocks(app).is_empty();
    if shows_none(app) {
        press(app, egui::Key::H);
    }
    assert!(
        !shows_none(app),
        "H did not unfold the history, the keyboard held by a field perhaps: {:?}",
        on_screen(app),
    );
}

/// Whether anything on screen holds this text, as a name or as a label's
/// value — a line of the history and the detail under it alike.
pub fn shows_or_says(app: &App, text: &str) -> bool {
    shows(app, text) || says(app, text)
}

/// Whether a text on screen reads exactly this, as a name or as a label's
/// value — a count, a heading, a line's detail.
pub fn reads(app: &App, text: &str) -> bool {
    app.get_all_by(|_| true)
        .any(|node| text_of(&node).as_deref() == Some(text))
}

/// Where a text reading exactly this stands, the first one found.
pub fn where_it_reads(app: &App, text: &str) -> Option<egui::Rect> {
    app.get_all_by(|_| true)
        .find(|node| text_of(node).as_deref() == Some(text))
        .map(|node| node.rect())
}

fn text_of(node: &egui_kittest::Node<'_>) -> Option<String> {
    let read = node.accesskit_node();
    read.label().or_else(|| read.value())
}

/// What a line of the history reads under its name: the text standing just
/// below the top of the line, within its width, that is no other line.
pub fn detail_of(app: &App, line: &str) -> Option<String> {
    let at = app
        .get_all_by(|_| true)
        .find(|node| text_of(node).as_deref() == Some(line))
        .unwrap_or_else(|| {
            panic!(
                "no line of the history reads « {line} »: {:?}",
                on_screen(app)
            )
        })
        .rect();
    let lines = steps(app);
    app.get_all_by(|_| true)
        .filter_map(|node| text_of(&node).map(|text| (text, node.rect())))
        .filter(|(text, _)| !lines.contains(text))
        .filter(|(_, rect)| {
            rect.top() >= at.top() + 4.0
                && rect.top() <= at.top() + 40.0
                && rect.left() < at.right()
                && rect.right() > at.left()
        })
        .min_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()))
        .map(|(text, _)| text)
}

/// The ellipse tool, its centre and the end of its first axis clicked, the
/// cursor then left where the second axis would reach: on the origin, which
/// pulls the point the cursor was first written as.
pub fn start_an_ellipse(app: &mut App) {
    click_exactly(app, "Ellipse");
    click_at_sketch_point(app, A_POINT_ABOVE_THE_ORIGIN);
    click_at_sketch_point(app, A_POINT_BELOW_AND_RIGHT);
    hover_at_sketch_point(app, DVec2::ZERO);
}

pub fn fields_at_the_cursor(app: &App) -> usize {
    app.query_all_by_role(egui::accesskit::Role::TextInput)
        .count()
}

/// The button of that name, for a word a heading or a label carries too — the
/// ribbon's `Variables` beside the panel it opens.
pub fn click_the_button(app: &mut App, label: &str) {
    let node = app
        .query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap_or_else(|| panic!("a button named {label}"));
    within_reach(label, node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// Types into the field waiting for this, the way a click then the keyboard
/// would.
pub fn type_into(app: &mut App, waiting_for: &str, text: &str) {
    app.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|node| node.accesskit_node().placeholder() == Some(waiting_for))
        .unwrap_or_else(|| panic!("a field waiting for {waiting_for}"))
        .focus();
    app.run();
    app.event(egui::Event::Text(text.to_owned()));
    app.run();
    hold_the_canvas(app);
}

/// What every field on screen holds, in the order they are drawn.
pub fn fields(app: &App) -> Vec<String> {
    app.query_all_by_role(egui::accesskit::Role::TextInput)
        .filter_map(|node| node.accesskit_node().value())
        .collect()
}

/// A key pressed and its character typed, the way a keyboard sends both.
pub fn key(app: &mut App, key: egui::Key, text: &str) {
    app.key_press(key);
    app.event(egui::Event::Text(text.to_owned()));
    app.run();
    app.run();
    hold_the_canvas(app);
}

/// Starts a line with one click, the cursor then left further along.
pub fn start_a_line(app: &mut App) {
    click(app, "Ligne (L)");
    click_at_sketch_point(app, A_POINT_ABOVE_THE_ORIGIN);
    hover_at_sketch_point(app, A_POINT_FURTHER_ALONG);
    app.run();
}

/// Types over whatever the field waiting for this holds, the way selecting
/// all of it first would.
pub fn type_over(app: &mut App, holding: &str, text: &str) {
    app.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|node| node.accesskit_node().value().as_deref() == Some(holding))
        .unwrap_or_else(|| panic!("a field holding {holding}"))
        .focus();
    app.run();
    app.event(egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    app.event(egui::Event::Text(text.to_owned()));
    app.run();
    hold_the_canvas(app);
}

/// A key pressed with the command key held, the way a shortcut is.
pub fn press_with_command(app: &mut App, key: egui::Key) {
    press_with(app, egui::Modifiers::COMMAND, key);
}

pub fn press_with(app: &mut App, modifiers: egui::Modifiers, key: egui::Key) {
    app.event(egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    });
    app.run();
    app.run();
    hold_the_canvas(app);
}

/// Whether a line of text on screen says this — a message, a heading — which
/// the tree carries as the value of a label rather than as its name.
pub fn says(app: &App, text: &str) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .filter_map(|node| node.accesskit_node().value())
        .any(|said| said.contains(text))
}

/// Takes what lies under `from` and lets it go over `to`, the pointer
/// travelling from one to the other as a hand would. The button is let go
/// with the pointer still there, so whatever is under it hears the drop.
pub fn drag_and_drop(app: &mut App, from: egui::Pos2, to: egui::Pos2) {
    app.hover_at(from);
    app.run();
    app.drag_at(from);
    app.run();
    app.hover_at(from + egui::vec2(12.0, 12.0));
    app.run();
    app.hover_at(to);
    app.run();
    app.event(egui::Event::PointerButton {
        pos: to,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    app.run();
    hold_the_canvas(app);
}

/// What every field on screen shows while nothing is typed in it — the
/// readout of what the cursor is doing — in the order they are drawn.
pub fn hints(app: &App) -> Vec<String> {
    app.query_all_by_role(egui::accesskit::Role::TextInput)
        .filter_map(|node| node.accesskit_node().placeholder().map(str::to_owned))
        .collect()
}

/// Every line of text on screen that says something — a message, a heading —
/// which the tree carries as the value of a label.
pub fn said(app: &App) -> Vec<String> {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .filter_map(|node| node.accesskit_node().value())
        .collect()
}

/// Every right-angle mark painted on the last frame: what it says, where, in
/// what colour.
pub fn right_angle_marks(app: &App) -> Vec<(String, egui::Pos2, egui::Color32)> {
    fn walk(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Pos2, egui::Color32)>) {
        match shape {
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            egui::epaint::Shape::Text(text) if text.galley.text() == "|_" => out.push((
                text.galley.text().to_owned(),
                text.visual_bounding_rect().center(),
                text.fallback_color,
            )),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &app.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// A click with these modifiers held, from the press to the release.
pub fn click_with(app: &mut App, at: egui::Pos2, modifiers: egui::Modifiers) {
    app.hover_at(at);
    app.event(egui::Event::ModifiersChanged(modifiers));
    app.run();
    press_and_let_go(app, at, egui::PointerButton::Primary, modifiers);
    app.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    app.run();
    hold_the_canvas(app);
}

/// The field a label names: the one it is attached to, or else the first drawn
/// to its right on the same row — a panel lays a label and its field side by
/// side.
pub fn the_field_beside<'tree>(app: &'tree App, label: &str) -> egui_kittest::Node<'tree> {
    use egui::accesskit::Role;

    if let Some(field) = app
        .query_all_by_role(Role::TextInput)
        .find(|field| field.accesskit_node().label().as_deref() == Some(label))
    {
        return field;
    }
    let named = app
        .get_all_by(|_| true)
        .find(|node| {
            let node = node.accesskit_node();
            node.role() != Role::TextInput
                && (node.label().as_deref() == Some(label)
                    || node.value().as_deref() == Some(label))
        })
        .unwrap_or_else(|| panic!("nothing on screen reads « {label} »: {:?}", on_screen(app)));
    let row = named.rect();
    app.query_all_by_role(Role::TextInput)
        .filter(|field| {
            let at = field.rect();
            at.min.x >= row.max.x - 1.0 && at.min.y <= row.center().y && row.center().y <= at.max.y
        })
        .min_by(|a, b| a.rect().min.x.total_cmp(&b.rect().min.x))
        .unwrap_or_else(|| panic!("no field stands beside « {label} »"))
}

/// What the field beside a label holds.
pub fn field_beside(app: &App, label: &str) -> String {
    the_field_beside(app, label)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

/// Types over the field beside a label, the way selecting all of it first
/// would.
pub fn type_beside(app: &mut App, label: &str, text: &str) {
    the_field_beside(app, label).focus();
    type_over_the_field_focused(app, text);
}

/// Whether the extrusion's step panel stands open, straight or around an
/// axis: its title, a line of text rather than the ribbon's button of the same
/// name.
pub fn the_extrusion_panel_is_open(app: &App) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .any(|node| {
            matches!(
                node.accesskit_node().value().as_deref(),
                Some("Extrusion droite" | "Révolution")
            )
        })
}

/// The field the extrusion panel types its depth in: the first drawn under
/// its heading « Profondeur », the panel laying a heading above its field.
pub fn the_depth_field(app: &App) -> egui_kittest::Node<'_> {
    use egui::accesskit::Role;

    let heading = app
        .query_all_by_role(Role::Label)
        .find(|node| node.accesskit_node().value().as_deref() == Some("Profondeur"))
        .unwrap_or_else(|| {
            panic!(
                "no extrusion panel reads « Profondeur », the screen saying {:?}",
                said(app)
            )
        })
        .rect();
    app.query_all_by_role(Role::TextInput)
        .filter(|field| {
            let at = field.rect();
            at.min.y >= heading.max.y - 1.0 && at.min.x <= heading.max.x
        })
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no field stands under « Profondeur »"))
}

/// What the extrusion panel's depth holds.
pub fn the_depth(app: &App) -> String {
    the_depth_field(app)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

/// Types over the extrusion panel's depth, the way selecting all of it first
/// would.
pub fn type_the_depth(app: &mut App, text: &str) {
    the_depth_field(app).focus();
    type_over_the_field_focused(app, text);
}

/// Types over the field just focused, selecting all of it first.
fn type_over_the_field_focused(app: &mut App, text: &str) {
    app.run();
    app.event(egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    app.event(egui::Event::Text(text.to_owned()));
    app.run();
    hold_the_canvas(app);
}

/// Whether a button on screen has a name starting with this.
pub fn a_button_reads(app: &App, label: &str) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .any(|read| read.starts_with(label))
}

/// The ribbon's button whose name starts with this, whichever tab it sits
/// under: the tabs are tried in turn until one offers it.
pub fn click_in_the_ribbon(app: &mut App, label: &str) {
    bring_into_the_ribbon(app, label);
    let node = the_ribbon_s(app, label).unwrap_or_else(|| {
        panic!(
            "no tab of the ribbon offers « {label} », showing {:?}",
            on_screen(app)
        )
    });
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// Opens the tab of the ribbon that offers a button whose name starts with
/// this, trying them in turn.
pub fn bring_into_the_ribbon(app: &mut App, label: &str) {
    for tab in ["Esquisse", "Extrusion", "Export"] {
        if the_ribbon_s(app, label).is_some() {
            break;
        }
        click_the_button(app, tab);
    }
}

/// The ribbon's button whose name starts with this, in the tab shown — never
/// the view bar's: the bar of #728 carries « Recadrer », « Vue en coupe » and
/// « Matière devant » too, and it stands inside the view, where no button of
/// the ribbon does.
pub fn the_ribbon_s<'a>(app: &'a App, label: &str) -> Option<egui_kittest::Node<'a>> {
    let view = drawing_area(app);
    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|read| read.starts_with(label))
                && !view.is_some_and(|view| view.contains_rect(node.rect()))
        })
}

/// The view bar's button whose name starts with this: the one standing inside
/// the view, where the ribbon's never does.
pub fn the_bar_s<'a>(app: &'a App, label: &str) -> egui_kittest::Node<'a> {
    let view = canvas(app);
    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|read| read.starts_with(label))
                && view.contains_rect(node.rect())
        })
        .unwrap_or_else(|| {
            panic!(
                "no button inside the view reads « {label} »: the view bar is not drawn, \
                 showing {:?}",
                on_screen(app)
            )
        })
}

/// The view bar's button whose name starts with this wherever it stands, past
/// the view's left edge under the panel included, where `the_bar_s` would not
/// find it: below the top of the view, where no button of the ribbon is.
pub fn the_bar_s_wherever_it_stands<'a>(
    app: &'a App,
    label: &str,
) -> Option<egui_kittest::Node<'a>> {
    let view = canvas(app);
    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|read| read.starts_with(label))
                && node.rect().top() >= view.top()
        })
}

/// The pill's button that finishes the sketch, found by where it stands: the
/// view holds it, which it holds of no button of the ribbon. It stands there
/// only while a sketch is open, so that absent reads as no sketch.
pub fn the_pill_s_finish<'a>(app: &'a App) -> Option<egui_kittest::Node<'a>> {
    let view = drawing_area(app)?;
    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|read| read.starts_with("Terminer"))
                && view.contains_rect(node.rect())
        })
}

/// Whether a sketch is open, read from the editor rather than the pill, so
/// that a test of the pill has a witness that is not the pill.
pub fn a_sketch_is_open(app: &App) -> bool {
    app.state()
        .where_the_view_shows_the_sketch_point(DVec2::ZERO)
        .is_some()
}

/// Finishes the open sketch with the pill's button, the way a hand does now
/// that the ribbon has no « Terminer » to offer by default (#732).
pub fn finish_the_sketch(app: &mut App) {
    let node = the_pill_s_finish(app).unwrap_or_else(|| {
        panic!(
            "no « Terminer » stands inside the view, so no sketch is open, showing {:?}",
            on_screen(app)
        )
    });
    within_reach("Terminer", node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// The mouse wheel turned towards the user over this place, thirty notches at
/// once, as a hand stepping well back from the part does.
pub fn step_back(app: &mut App, over: egui::Pos2) {
    app.hover_at(over);
    app.run();
    app.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -30.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    });
    app.run();
    hold_the_canvas(app);
}

/// The settings of someone who has put the four commands #732 took off the
/// default ribbon back on it, at the end of its first tab.
pub fn the_moved_commands_put_back() -> larissa_prefs::Settings {
    use larissa_prefs::{Command, Item};
    let mut settings = larissa_prefs::Settings::default();
    if let Some(Item::Group { items, .. }) = settings.toolbar.items.first_mut() {
        items.extend(
            [
                Command::Reframe,
                Command::SectionView,
                Command::NextMatterInFront,
                Command::FinishSketch,
            ]
            .map(Item::Command),
        );
    }
    settings
}

/// Whether the preferences' toolbar page offers this command to be put on the
/// bar: its name standing on the row of an « Ajouter » in the list of the
/// commands outside the bar. A command the bar holds is listed nowhere there,
/// so no row of the tree can be taken for it.
pub fn offered_outside_the_bar(app: &App, name: &str) -> bool {
    use egui::accesskit::Role;

    let Some(window) = app
        .query_all_by_role(Role::Window)
        .find(|node| node.accesskit_node().label().as_deref() == Some("Préférences"))
    else {
        return false;
    };
    let laid: Vec<(Role, Option<String>, egui::Rect)> = window
        .children_recursive()
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .map(|node| {
            let read = node.accesskit_node();
            (
                read.role(),
                read.label().or_else(|| read.value()),
                node.rect(),
            )
        })
        .collect();
    laid.iter()
        .filter(|(role, said, _)| *role == Role::Button && said.as_deref() == Some("Ajouter"))
        .any(|(_, _, add)| {
            laid.iter().any(|(_, said, at)| {
                said.as_deref() == Some(name)
                    && (at.center().y - add.center().y).abs() <= 4.0
                    && at.right() <= add.left() + 1.0
            })
        })
}

pub fn click_in_the_bar(app: &mut App, label: &str) {
    let node = the_bar_s(app, label);
    within_reach(label, node.rect().center(), app.ctx.content_rect());
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// What the view bar holds, left to right, and where: the name of each button
/// and the text of each label inside the view on the row of its « Recadrer ».
/// A container `egui` lays out has no bounds to read, and the run of glyphs
/// under a text would read it twice.
pub fn the_view_bar(app: &App) -> Vec<(String, egui::Rect)> {
    let view = canvas(app);
    let row = the_bar_s(app, "Recadrer").rect();
    let mut held: Vec<(String, egui::Rect)> = app
        .get_all_by(|_| true)
        .filter(|node| {
            let read = node.accesskit_node();
            read.bounding_box().is_some() && read.role() != egui::accesskit::Role::TextRun
        })
        .filter(|node| view.contains_rect(node.rect()))
        .filter(|node| (row.min.y..=row.max.y).contains(&node.rect().center().y))
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            (!text.is_empty()).then(|| (text.to_string(), node.rect()))
        })
        .collect();
    held.sort_by(|one, other| one.1.min.x.total_cmp(&other.1.min.x));
    held
}

/// What the coordinates at the right end of the view bar read.
pub fn the_bar_s_coordinates(app: &App) -> String {
    the_view_bar(app)
        .pop()
        .map(|(text, _)| text)
        .unwrap_or_else(|| panic!("the view bar reads nothing"))
}

/// The button of the tree, or of a panel, that reads exactly this — never a
/// text of the title bar or of the pill, which may carry the same words, nor a
/// button of a ribbon laid above the view: its « Contraintes » reads as the
/// tree's row does.
pub fn the_row<'a>(app: &'a App, name: &str) -> Option<egui_kittest::Node<'a>> {
    let view = drawing_area(app);
    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node().label().as_deref() == Some(name)
                && !view.is_some_and(|view| node.rect().bottom() <= view.top())
        })
}

pub fn in_the_tree(app: &App, name: &str) -> bool {
    the_row(app, name).is_some()
}

/// What every button standing over the view reads — the chips of a floating
/// panel among them, and never a row of the tree, which reads the same names
/// beside the view.
pub fn buttons_over_the_view(app: &App) -> Vec<String> {
    let view = canvas(app);
    app.query_all_by_role(egui::accesskit::Role::Button)
        .filter(|node| view.contains_rect(node.rect()))
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

/// Two presses and releases close enough in time for egui to read one
/// double-click: each frame of the harness otherwise moves the clock a quarter
/// of a second, past what a double-click allows.
pub fn double_click(app: &mut App, label: &str) {
    let at = the_row(app, label)
        .unwrap_or_else(|| panic!("no button reads « {label} »"))
        .rect()
        .center();
    double_click_at(app, at);
}

/// The same at a place read off the frame: a row of the library's column,
/// which the recent list beside it names the same.
pub fn double_click_at(app: &mut App, at: egui::Pos2) {
    app.hover_at(at);
    app.run();
    let start = app.ctx.input(|input| input.time);
    for (rank, pressed) in [true, false, true, false].into_iter().enumerate() {
        app.input_mut().time = Some(start + 0.02 * (rank as f64 + 1.0));
        app.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        app.step();
    }
    app.input_mut().time = None;
    app.run();
    hold_the_canvas(app);
}

pub fn right_click(app: &mut App, label: &str) {
    let at = the_row(app, label)
        .unwrap_or_else(|| panic!("no button reads « {label} »"))
        .rect()
        .center();
    app.hover_at(at);
    app.run();
    press_and_let_go(
        app,
        at,
        egui::PointerButton::Secondary,
        egui::Modifiers::NONE,
    );
    hold_the_canvas(app);
}

/// The lines of the history shown, in order, each its number and its name:
/// « 2. Trait ». Its detail is a text of its own, under it — see `detail_of`.
pub fn steps(app: &App) -> Vec<String> {
    on_screen(app)
        .into_iter()
        .filter(|label| {
            label
                .split_once(". ")
                .is_some_and(|(rank, _)| rank.parse::<usize>().is_ok())
        })
        .collect()
}

/// The titles of the blocks of the history, « Modèle · 2 actions », in order.
pub fn blocks(app: &App) -> Vec<String> {
    let titles = on_screen(app).into_iter();
    titles.filter(|label| is_a_block(label)).collect()
}

fn is_a_block(label: &str) -> bool {
    label.starts_with("Modèle · ")
}

/// The lines and the titles of the blocks, in the order they are listed.
pub fn steps_and_blocks(app: &App) -> Vec<String> {
    let lines = steps(app);
    let shown = on_screen(app).into_iter();
    shown
        .filter(|label| is_a_block(label) || lines.contains(label))
        .collect()
}

/// Clicks the title of the block of that rank, the list rolled to it.
pub fn click_the_block(app: &mut App, rank: usize) {
    let title = |app: &App| {
        let buttons = app.query_all_by_role(egui::accesskit::Role::Button);
        let mut titles = buttons.filter(|node| {
            let label = node.accesskit_node().label();
            label.is_some_and(|label| is_a_block(&label))
        });
        let title = titles.nth(rank);
        title
            .unwrap_or_else(|| panic!("no block of rank {rank}: {:?}", on_screen(app)))
            .rect()
    };
    click_rolled_to(app, title);
}

/// The boxes on the lines of the unfolded blocks, in order: the line each keeps,
/// whether it is ticked, and whether a click moves it.
pub fn boxes(app: &App) -> Vec<(String, bool, bool)> {
    let boxes = app.query_all_by_role(egui::accesskit::Role::CheckBox);
    boxes
        .filter_map(|node| {
            let node = node.accesskit_node();
            let line = node.label()?.strip_prefix(KEEP)?.to_string();
            let ticked = node.toggled() == Some(egui::accesskit::Toggled::True);
            Some((line, ticked, !node.is_disabled()))
        })
        .collect()
}

/// Said by the box of a line, before what the line reads.
const KEEP: &str = "Garder ";

/// Clicks the box of that line, the list rolled to it.
pub fn tick(app: &mut App, line: &str) {
    click_rolled_to(app, |app| {
        let mut boxes = app.query_all_by_role(egui::accesskit::Role::CheckBox);
        let found = boxes.find(|node| {
            let label = node.accesskit_node().label();
            label.is_some_and(|label| label.strip_prefix(KEEP) == Some(line))
        });
        found
            .unwrap_or_else(|| panic!("no box for « {line} »: {:?}", on_screen(app)))
            .rect()
    });
}

/// Clicks what reads `label` in the history, the list rolled to it.
pub fn click_in_the_history(app: &mut App, label: &str) {
    click_rolled_to(app, |app| {
        let button = app
            .query_all_by_role(egui::accesskit::Role::Button)
            .find(|node| node.accesskit_node().label().as_deref() == Some(label));
        button
            .unwrap_or_else(|| panic!("no « {label} »: {:?}", on_screen(app)))
            .rect()
    });
}

/// The list shows a few lines at a time, and one rolled out of it takes no
/// click: it is rolled back to its top, then down.
fn click_rolled_to(app: &mut App, place: impl Fn(&App) -> egui::Rect) {
    roll_the_history(app, TO_ITS_TOP);
    for _ in 0..200 {
        let at = place(app);
        let list = the_history_s_list(app);
        if list.min <= at.top() && at.bottom() <= list.max {
            click_at(app, at.center());
            hold_the_canvas(app);
            return;
        }
        roll_the_history(app, -20.0);
    }
    panic!(
        "the history does not roll to it: {:?}",
        steps_and_blocks(app)
    );
}

const TO_ITS_TOP: f32 = 10_000.0;

/// Room the panel keeps under the list of the history, what the list runs into it
/// left out.
const UNDER_THE_HISTORY: f32 = 6.0;

/// How far down the window the list of the history goes.
fn the_history_s_list(app: &App) -> egui::Rangef {
    let header = where_it_reads(app, "Historique");
    let header = header.unwrap_or_else(|| panic!("no « Historique »: {:?}", on_screen(app)));
    egui::Rangef::new(
        header.bottom(),
        app.ctx.content_rect().bottom() - UNDER_THE_HISTORY,
    )
}

fn roll_the_history(app: &mut App, by: f32) {
    let across = where_it_reads(app, "Historique").expect("its header");
    let list = the_history_s_list(app);
    app.hover_at(egui::pos2(across.center().x, list.center()));
    app.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, by),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    });
    app.run();
}

/// Unfolds every block, those a click folds being clicked twice, and leaves
/// none selected and the list at its top.
pub fn unfold_the_blocks(app: &mut App) {
    let count = blocks(app).len();
    for rank in 0..count {
        let shown = steps(app).len();
        click_the_block(app, rank);
        if steps(app).len() < shown {
            click_the_block(app, rank);
        }
    }
    if count > 0 {
        press(app, egui::Key::Escape);
        roll_the_history(app, TO_ITS_TOP);
    }
}

/// Where the application opened for `test` keeps the part of that name: the
/// folder it makes new parts in, `larissa_prefs::locations::default_projects_dir`.
pub fn the_part_s_file(test: &str, named: &str) -> PathBuf {
    larissa_prefs::locations::default_projects_dir(&locations_of(test))
        .join(format!("{named}.lpart"))
}

/// The part of that name as the application puts it away, read back from its
/// file. The application is left on the home screen.
pub fn the_part_put_away(app: &mut App, test: &str, named: &str) -> larissa_part::PartDocument {
    click(app, "Accueil");
    let path = the_part_s_file(test, named);
    larissa_part::PartDocument::load(&larissa_app::adapters::files::DiskFiles, &path)
        .unwrap_or_else(|err| panic!("the part at {path:?} does not open: {err:?}"))
}

/// The corners of the rectangle `a_block` raises, and a point inside it,
/// points of its sketch on YZ: those `keeping_a_section.rs` tuned.
pub const THE_BLOCK_S_CORNERS: [DVec2; 2] = [DVec2::new(-8.82, 44.59), DVec2::new(123.83, -52.69)];
pub const ON_THE_BLOCK: DVec2 = DVec2::new(57.5, -4.05);

/// Where a section of the block along YZ, through its middle, 5 mm into its
/// 10, shows its cut: a plane off the origin.
pub const ON_THE_CUT: DVec3 = DVec3::new(5.0, 46.2, -2.47);

/// A part named « Bloc », a block raised 10 mm off a rectangle drawn on the
/// plane YZ, its sketch then finished.
pub fn a_block(test: &str) -> App {
    a_block_with(test, larissa_prefs::Settings::default())
}

/// `a_block`, in an application opened on these settings.
pub fn a_block_with(test: &str, settings: larissa_prefs::Settings) -> App {
    let mut app = open_held_with(test, settings);
    make_a_block(&mut app);
    app
}

/// What the hand does for `a_block`, from the home screen of an application
/// whose canvas is held.
pub fn make_a_block(app: &mut App) {
    create_a_part(app, "Bloc");
    start_a_sketch(app);
    click(app, "Rectangle (R)");
    click_at_sketch_point(app, THE_BLOCK_S_CORNERS[0]);
    click_at_sketch_point(app, THE_BLOCK_S_CORNERS[1]);
    click_exactly(app, "Extrusion");
    click_the_button(app, "1");
    click(app, "Ajout de matière");
    click_at_sketch_point(app, ON_THE_BLOCK);
    click(app, "Appliquer");
    press(app, egui::Key::Escape);
    finish_the_sketch(app);
    click_the_button(app, "Esquisse");
    assert!(
        !a_sketch_is_open(app),
        "the sketch the block was raised from is still being edited, showing {:?}",
        on_screen(app),
    );
}

/// The button above the view that reads exactly this: the ribbon's, never a row
/// of the tree that reads the same, as « Réseau circulaire » does once a
/// pattern stands.
pub fn click_the_ribbon_button_named(app: &mut App, label: &str) {
    let view = canvas(app);
    let node = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| {
            node.accesskit_node().label().as_deref() == Some(label)
                && node.rect().bottom() <= view.top()
        })
        .unwrap_or_else(|| panic!("the ribbon offers no « {label} »: {:?}", on_screen(app)));
    node.click();
    app.run();
    hold_the_canvas(app);
}

/// Every button of the tree, top to bottom, with where it stands: the buttons
/// beside the view, the panel's chips and the ribbon left out.
pub fn rows_of_the_tree(app: &App) -> Vec<(String, egui::Rect)> {
    let view = canvas(app);
    let mut rows: Vec<(String, egui::Rect)> = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| stands_beside_the_view(app, node.rect()))
        .filter(|node| node.rect().top() >= view.top())
        .filter_map(|node| Some((node.accesskit_node().label()?, node.rect())))
        .collect();
    rows.sort_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()));
    rows
}
