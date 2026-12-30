//! Closes #1452.
//! - A picture that takes longer than two seconds to take lets the server end on
//!   a success, with the picture written —
//!   `a_picture_longer_than_two_seconds_is_written_before_the_server_ends`; the
//!   same when a command was still computing as the client left, and ended in
//!   time — `a_slow_picture_that_follows_a_command_is_written_too`; and what a
//!   command draws is waited for as the last picture is —
//!   `a_drawing_a_command_asked_for_is_over_before_the_server_ends`,
//!   `the_picture_of_a_part_left_for_another_is_over_before_the_server_ends`
//! - A command still computing when the client leaves holds the end back no
//!   longer than today —
//!   `a_command_still_computing_does_not_hold_the_end_back`
//! - The process ends within a bound, whatever the picture does: one that never
//!   ends — `a_picture_that_never_ends_does_not_keep_the_server`; one that
//!   panics — `a_picture_that_panics_does_not_keep_the_server`
//!
//! The crash itself is not looked for: it wants a graphics library, a slow
//! machine and luck. What is held is what makes it impossible: the process is
//! still there when the drawing ends, and when what draws is let go of. A
//! process of its own serves, this very binary started again on
//! `the_server_of_these_tests`: it runs `serve` over real stdin and stdout, with
//! something that draws as slowly as told and notes in a file what it is at.

mod mcp_client;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use larissa_app::adapters::files::DiskFiles;
use larissa_mcp::{Asked, NoPicture, Pictures, Session, Taken};
use larissa_part::{Entry, FileError, Files, Folders, PartDocument, Picture};
use mcp_client::{Client, Folder};
use serde_json::{Value, json};

const FOLDER: &str = "LARISSA_TEST_SERVES_IN";
const PICTURE_TAKES: &str = "LARISSA_TEST_PICTURE_TAKES";
const LOOK_TAKES: &str = "LARISSA_TEST_LOOK_TAKES";
const READING_TAKES: &str = "LARISSA_TEST_READING_TAKES";
const PANICS: &str = "LARISSA_TEST_PICTURE_PANICS";

/// Longer than the two seconds the end once left to any picture.
const SLOW: Duration = Duration::from_secs(3);
const NEVER_ENDS: Duration = Duration::from_secs(3600);
const TO_LET_GO: Duration = Duration::from_millis(200);
/// Longer than the seven seconds a drawing asked for by a command once had: five
/// that `rmcp` leaves to what is not answered yet, then the two of the end.
const SLOWER_THAN_ANY_ANSWER: Duration = Duration::from_secs(8);
/// Those seven seconds, and room for a busy machine; under what they would be
/// with the time of a picture added.
const AS_LONG_AS_A_COMMAND_IS_LEFT: Duration = Duration::from_secs(10);
/// With nothing left to wait for.
const SOON: Duration = Duration::from_secs(5);

fn told(variable: &str) -> Duration {
    let millis = std::env::var(variable).ok().and_then(|it| it.parse().ok());
    Duration::from_millis(millis.unwrap_or(0))
}

fn notes_in(folder: &Path) -> PathBuf {
    folder.join("notes.txt")
}

/// Its presence makes the next readings of a part as slow as told.
fn slow_reading_in(folder: &Path) -> PathBuf {
    folder.join("read-slowly")
}

struct Notes(PathBuf);

impl Notes {
    fn note(&self, what: &str) {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(notes_in(&self.0))
            .expect("the notes open");
        file.write_all(format!("{what}\n").as_bytes())
            .expect("a note is written");
    }

    fn during(&self, what: &str, takes: Duration) {
        self.note(&format!("{what} begins"));
        std::thread::sleep(takes);
        self.note(&format!("{what} ends"));
    }
}

/// Its first picture is as slow as told, and those after it are not.
struct SlowPictures {
    notes: Notes,
    first_takes: Duration,
}

impl Pictures for SlowPictures {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        self.notes.during("look", told(LOOK_TAKES));
        let taken = |view: &_| Taken {
            view: *view,
            png: vec![0],
            written: Vec::new(),
            hidden: Vec::new(),
            left_off: Vec::new(),
            not_drawn: Vec::new(),
        };
        Ok(asked.views.iter().map(taken).collect())
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        let takes = std::mem::take(&mut self.first_takes);
        self.notes.during("picture", takes);
        assert!(std::env::var_os(PANICS).is_none(), "the drawing panics");
        Picture::new(1, 1, vec![7, 0, 0, 255])
    }
}

impl Drop for SlowPictures {
    fn drop(&mut self) {
        self.notes.during("letting go", TO_LET_GO);
    }
}

struct SlowFiles(Notes);

impl Files for SlowFiles {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        if slow_reading_in(&self.0.0).exists() {
            self.0.during("reading", told(READING_TAKES));
        }
        Files::read(&DiskFiles, path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        Files::write(&DiskFiles, path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        Files::exists(&DiskFiles, path)
    }

    fn is_same_file(&self, one: &Path, other: &Path) -> bool {
        DiskFiles.is_same_file(one, other)
    }
}

impl Folders for SlowFiles {
    fn entries(&self, folder: &Path) -> Result<Vec<Entry>, FileError> {
        DiskFiles.entries(folder)
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        DiskFiles.create(folder)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        DiskFiles.rename(from, to)
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        DiskFiles.discard(path)
    }
}

/// Ends its process as `main` does, the moment `serve` answers.
#[test]
#[ignore = "the server the other tests start, which serves nobody by itself"]
fn the_server_of_these_tests() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    // What the harness writes before a test may leave its line open.
    println!();
    let session = Session::new(
        SlowFiles(Notes(folder.clone())),
        chrono::Utc::now,
        Some(folder.clone()),
    )
    .with_pictures(SlowPictures {
        notes: Notes(folder),
        first_takes: told(PICTURE_TAKES),
    });
    let served = larissa_mcp::serve(session);
    std::process::exit(i32::from(served.is_err()));
}

struct Served {
    client: Client,
    folder: Folder,
}

impl Served {
    /// On a part with a line, which has no picture yet.
    fn on_a_part(test: &str, told: &[(&str, Duration)]) -> Self {
        Self::on_a_part_with(test, |command| {
            for (variable, takes) in told {
                command.env(variable, takes.as_millis().to_string());
            }
        })
    }

    fn on_a_part_with(test: &str, tell: impl FnOnce(&mut Command)) -> Self {
        let folder = Folder::new(test);
        let mut command =
            Command::new(std::env::current_exe().expect("the test binary knows its path"));
        command
            .args(["--exact", "the_server_of_these_tests"])
            .args(["--ignored", "--nocapture"])
            .env(FOLDER, folder.path());
        tell(&mut command);
        let client = Client::run(&mut command);
        let mut served = Self { client, folder };
        served.client.initialize();
        served.done("create_part", json!({"name": "Bracket"}));
        served.done("start_sketch", json!({"plane": "xy"}));
        served.done(
            "draw_line",
            json!({"sketch": 1, "from": {"x": 0, "y": 0}, "to": {"x": 30, "y": 0}}),
        );
        served
    }

    fn done(&mut self, tool: &str, arguments: Value) {
        let called = self.client.call(tool, arguments);
        assert!(!called.is_error, "{tool} was refused: {}", called.text);
    }

    /// Gives a command and comes back once the server is at `what`.
    fn is_at(&mut self, what: &str, tool: &str, arguments: Value) {
        let call = json!({"name": tool, "arguments": arguments});
        self.client.send_request("tools/call", call);
        let deadline = Instant::now() + Duration::from_secs(30);
        while !self.notes().contains(&format!("{what} begins")) {
            assert!(Instant::now() < deadline, "{tool} never came to {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn is_reading_slowly(&mut self) {
        std::fs::write(slow_reading_in(self.folder.path()), "").expect("the mark is laid");
        self.is_at("reading", "undo", json!({}));
    }

    fn notes(&self) -> Vec<String> {
        let notes = std::fs::read_to_string(notes_in(self.folder.path())).unwrap_or_default();
        notes.lines().map(str::to_string).collect()
    }

    /// The process is gone: whatever began and did not end was cut short.
    fn ends_with_nothing_cut_short(&mut self) {
        assert!(
            self.client.close_and_wait(),
            "the server ended on a failure"
        );
        let notes = self.notes();
        for what in ["picture", "letting go"] {
            assert!(
                notes.contains(&format!("{what} ends")),
                "the process ended before the end of: {what}. It noted {notes:?}"
            );
        }
        let of = |end: &str| notes.iter().filter(|note| note.ends_with(end)).count();
        assert_eq!(of(" begins"), of(" ends"), "cut short: {notes:?}");
    }

    fn has_its_picture(&self, part: &str) -> bool {
        let path = self.folder.path().join(part);
        PartDocument::picture_in(&DiskFiles, &path)
            .is_some_and(|picture| picture.pixels() == [7, 0, 0, 255])
    }
}

#[test]
fn a_picture_longer_than_two_seconds_is_written_before_the_server_ends() {
    let mut served = Served::on_a_part("a_slow_picture", &[(PICTURE_TAKES, SLOW)]);

    served.ends_with_nothing_cut_short();

    assert!(served.has_its_picture("Bracket.lpart"));
}

#[test]
fn a_slow_picture_that_follows_a_command_is_written_too() {
    let reading = Duration::from_millis(500);
    let takes = [(READING_TAKES, reading), (PICTURE_TAKES, SLOW)];
    let mut served = Served::on_a_part("a_picture_after_a_command", &takes);
    served.is_reading_slowly();
    std::fs::remove_file(slow_reading_in(served.folder.path())).expect("the mark is taken off");

    served.ends_with_nothing_cut_short();

    assert!(served.has_its_picture("Bracket.lpart"));
}

#[test]
fn a_drawing_a_command_asked_for_is_over_before_the_server_ends() {
    let mut served = Served::on_a_part("a_slow_look", &[(LOOK_TAKES, SLOWER_THAN_ANY_ANSWER)]);
    served.is_at("look", "look_at_part", json!({}));

    served.ends_with_nothing_cut_short();
}

#[test]
fn the_picture_of_a_part_left_for_another_is_over_before_the_server_ends() {
    let mut served = Served::on_a_part("a_part_left", &[(PICTURE_TAKES, SLOWER_THAN_ANY_ANSWER)]);
    served.is_at("picture", "create_part", json!({"name": "Other"}));

    served.ends_with_nothing_cut_short();
}

#[test]
fn a_command_still_computing_does_not_hold_the_end_back() {
    let mut served = Served::on_a_part("a_command_computing", &[(READING_TAKES, NEVER_ENDS)]);
    served.done("look_at_part", json!({}));
    served.done("create_part", json!({"name": "Other"}));
    served.done("start_sketch", json!({"plane": "xy"}));
    served.is_reading_slowly();

    let left = Instant::now();
    let is_a_success = served.client.close_and_wait();
    let stayed = left.elapsed();

    assert!(is_a_success, "the server ended on a failure");
    assert!(
        stayed < AS_LONG_AS_A_COMMAND_IS_LEFT,
        "a command held the end back for {stayed:?}"
    );
}

#[test]
fn a_picture_that_never_ends_does_not_keep_the_server() {
    let mut served = Served::on_a_part("an_endless_picture", &[(PICTURE_TAKES, NEVER_ENDS)]);

    served.client.close_and_wait();

    let notes = served.notes();
    assert!(notes.contains(&"picture begins".to_string()), "{notes:?}");
    assert!(!notes.contains(&"picture ends".to_string()), "{notes:?}");
}

#[test]
fn a_picture_that_panics_does_not_keep_the_server() {
    let mut served = Served::on_a_part_with("a_panicking_picture", |command| {
        command.env(PANICS, "yes");
    });

    let left = Instant::now();
    served.ends_with_nothing_cut_short();
    let stayed = left.elapsed();

    assert!(
        stayed < SOON,
        "a picture that panicked is waited for: {stayed:?}"
    );
    assert!(!served.has_its_picture("Bracket.lpart"));
}
