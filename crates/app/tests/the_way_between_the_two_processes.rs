//! Slice 3 of #1369, the adapter: what carries the questions of a server
//! (`larissa-3d --mcp`) to the running application and brings its answers back,
//! over a local socket, with no window here. The messages are held in
//! `crates/mcp/tests/what_the_two_sides_say.rs`, and what a session makes of
//! each `NoAnswer` in `crates/mcp/tests/the_application_goes_or_refuses.rs`.
//!
//! ```text
//! // larissa_app::ports::models — what the shell hears of the servers
//! pub struct Heard { pub server: u64, pub said: Said }   // a number per conversation
//! pub enum Said {
//!     Asked(Question, Reply),    // `Open` or `Do`
//!     CalledOff,                 // the `Do` not answered yet is no longer wanted
//!     Gone,                      // that server is no more, whatever it still waits for
//! }
//! impl Reply { pub fn with(self, answer: Answer) }      // nobody left to hear: nothing happens
//!
//! // larissa_app::adapters::local_socket
//! #[derive(Clone)] pub struct Address;
//! impl Address {
//!     pub fn of(locations: &Locations) -> Self;         // what `main` uses, on both sides
//!     pub fn in_folder(folder: &Path) -> Self;          // a folder of its own, made when listening
//!     #[cfg(unix)] pub fn socket(&self) -> PathBuf;
//!     /// The longest line said or heard there, on either side: 256 MB, pictures
//!     /// and exports included, unless this is called.
//!     pub fn taking_messages_of_at_most(self, bytes: usize) -> Self;
//! }
//! /// The application's side. Dropped, it is heard no more and the address is free.
//! pub fn listen(at: &Address, hears: impl Fn(Heard) + Send + Sync + 'static)
//!     -> Result<Listening, NotListening>;
//! pub enum NotListening { Taken, Failed(std::io::Error) }   // Debug
//! /// The server's side, the port of `larissa_mcp`. Connects when first asked,
//! /// keeps its conversation, and begins another when the application went away.
//! pub struct TheApplication;
//! impl TheApplication {
//!     pub fn at(address: &Address) -> Self;
//!     /// How long the answer to `Open` is waited for, and the one to a `Do` once
//!     /// it is called off: 5 seconds unless this is called. Past it, `Silent`.
//!     pub fn waiting_at_most(self, at_most: Duration) -> Self;
//! }
//! impl RunningApplication for TheApplication
//! ```
//!
//! `hears` is called from threads of the adapter's, and may keep the `Reply` for
//! as long as it wants: the end of that server is told meanwhile. One line of
//! JSON a message, both ways.
//!
//! - `every_message_goes_across_whole`, pictures of megabytes among them
//! - `with_no_application_the_answer_is_there_at_once`: never started, or closed
//! - `an_address_left_by_a_crash_is_taken_over`
//! - `a_second_application_finds_the_address_taken`, the first one is still
//!   heard, and the same server finds the one that comes after it
//! - `an_application_killed_in_the_middle_is_gone`: before its answer, or with
//!   half of it said; `words_nobody_reads_are_said_so`
//! - `a_server_killed_in_the_middle_is_gone_and_the_next_one_is_heard`: with half
//!   a question said, or with its question not answered yet
//! - `a_command_called_off_is_told_once_and_its_answer_waited_for`
//! - `what_is_open_never_answered_is_given_up`, and an answer that comes too late
//!   is not taken for that of the next question;
//!   `what_is_open_is_called_off_while_it_is_waited_for`;
//!   `a_command_called_off_and_never_answered_is_given_up`
//! - `an_answer_too_long_becomes_a_refusal_and_the_conversation_goes_on`,
//!   `a_question_too_long_is_refused_before_it_is_said`: `Answer::Refused`, in
//!   words that do not claim that nothing was done;
//!   `a_line_that_never_ends_ends_its_conversation_alone`, on both sides
//! - `a_server_nobody_can_answer_any_more_is_let_go_of`: on Linux alone, whose
//!   system says that the other side stopped reading
//! - `two_servers_are_told_apart_and_neither_waits_for_the_other`
//! - `the_address_is_reached_by_its_user_alone`: a folder made for it, or one
//!   that others could read
//! - `an_address_too_long_for_the_system_is_nobody_s`: refused, with no panic

mod meeting;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use larissa_app::adapters::local_socket::{
    Address, Listening, NotListening, TheApplication, listen,
};
use larissa_app::ports::models::{Heard, Reply, Said};
use larissa_mcp::{
    Answer, Command, Held, NoAnswer, Note, PartOnScreen, PartTold, Question, Report,
    RunningApplication, Shown, View, Where,
};
use larissa_part::PartDocument;
use meeting::Meeting;
use serde_json::{Value, json};

/// Past this something hangs, however slow the machine.
const WITHIN: Duration = Duration::from_secs(20);

/// What is not felt as a wait, with room for a machine under load.
const AT_ONCE: Duration = Duration::from_secs(1);

fn open() -> Question {
    Question::Open {
        version: "2.4.0".to_string(),
        stopped: false,
    }
}

fn a_line_drawn() -> Question {
    let arguments = json!({"sketch": 1, "from": {"x": 0.1, "y": -3}, "to": {"x": 1e-9, "y": 7}});
    let command = Command::read("draw_line", arguments).expect("it is read");
    let held = Some(Held::Steps(vec![4, 9]));
    given("/parts/The \"big\" one\n\u{e9}.lpart", &command, held)
}

fn given(path: &str, command: &Command, held: Option<Held>) -> Question {
    let said = json!({"do": {
        "path": path, "command": command, "held": held, "told": what_is_told(),
    }});
    serde_json::from_value(said).expect("it is read")
}

fn what_is_told() -> PartTold {
    let made = "2026-12-29T08:00:00Z".parse().expect("a date");
    let mut part = PartDocument::new("Bracket", made);
    part.apply(larissa_part::Operation::CreateSketch {
        plane: larissa_sketch::WorkPlane::XY,
        on: None,
    });
    PartTold::of(&part, None)
}

fn nothing_open(version: &str) -> Answer {
    Answer::Open {
        version: version.to_string(),
        part: None,
        stopped: false,
    }
}

fn written(question: &Question) -> Value {
    serde_json::to_value(question).expect("a question is written")
}

fn ask(server: &mut TheApplication, question: &Question) -> Result<Answer, NoAnswer> {
    server.ask(question, &|| false)
}

/// An application that answers every question the same.
fn answering(at: &Address, answer: Answer) -> Listening {
    let hears = move |heard: Heard| {
        if let Said::Asked(_, reply) = heard.said {
            reply.with(answer.clone());
        }
    };
    listen(at, hears).expect("the address is free")
}

/// An application that keeps what it hears, for the test to answer.
fn keeping(at: &Address) -> (Listening, Receiver<Heard>) {
    let (sender, heard) = mpsc::channel();
    let hears = move |said: Heard| {
        let _ = sender.send(said);
    };
    (listen(at, hears).expect("the address is free"), heard)
}

fn next(heard: &Receiver<Heard>) -> Heard {
    heard.recv_timeout(WITHIN).expect("something is heard")
}

fn next_question(heard: &Receiver<Heard>) -> (u64, Question, Reply) {
    let Heard { server, said } = next(heard);
    match said {
        Said::Asked(question, reply) => (server, question, reply),
        Said::CalledOff => panic!("a command is called off, where a question is expected"),
        Said::Gone => panic!("server {server} is gone, where a question is expected"),
    }
}

/// Bytes no compression nor repetition makes short.
fn a_picture_of(bytes: usize) -> Vec<u8> {
    let mut state = 0x2545_f491_u32;
    let next = |_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state.to_le_bytes()[0]
    };
    (0..bytes).map(next).collect()
}

fn a_report_with_pictures() -> Report {
    Report {
        made: vec!["line 1".to_string()],
        notes: vec![Note::ReadAgain],
        answer: Some(json!({"volume": 12000.000000000002, "said": "a\nb"})),
        pictures: vec![
            Shown {
                view: View::ThreeQuarter,
                png: a_picture_of(3_000_000),
            },
            Shown {
                view: View::Top,
                png: a_picture_of(1),
            },
        ],
        done: Some(Where::OnTheScreen),
        ..Report::default()
    }
}

#[test]
fn every_message_goes_across_whole() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let part = PartOnScreen {
        path: "/parts/Cl\u{e9}.lpart".into(),
        name: "Cl\u{e9}".to_string(),
        reference: true,
        mm_per_unit: Some(25.4),
    };
    let exchanges = [
        (open(), nothing_open("2.4.0")),
        (
            open(),
            Answer::Open {
                version: "2.4.0".to_string(),
                part: Some(part),
                stopped: true,
            },
        ),
        (a_line_drawn(), Answer::NotOpen { laid: true }),
        (a_line_drawn(), Answer::Refused("no\nsuch face".to_string())),
        (
            a_line_drawn(),
            Answer::RefusedOnce {
                said: "yours again".to_string(),
                held: None,
                told: what_is_told(),
            },
        ),
        (
            a_line_drawn(),
            Answer::Done {
                report: a_report_with_pictures(),
                file: Some(a_picture_of(2_000_000)),
                held: Some(Held::WholePart),
                told: what_is_told(),
            },
        ),
        (open(), nothing_open("2.4.0")),
    ];
    let mut server = TheApplication::at(&meeting.address());

    for (question, answer) in exchanges {
        let asked = thread::spawn({
            let question = question.clone();
            move || (ask(&mut server, &question), server)
        });
        let (_, arrived, reply) = next_question(&heard);
        assert_eq!(written(&arrived), written(&question));
        reply.with(answer.clone());
        let (said, back) = asked.join().expect("the server's side holds");
        assert!(said == Ok(answer), "the answer to {arrived:?} came changed");
        server = back;
    }
}

fn is_told_at_once(server: &mut TheApplication, what: &str) {
    let since = Instant::now();
    let said = ask(server, &open());
    let took = since.elapsed();
    assert_eq!(said, Err(NoAnswer::NotRunning), "{what}");
    assert!(took < AT_ONCE, "{what}: {took:?} to say that none runs");
}

#[test]
fn with_no_application_the_answer_is_there_at_once() {
    let meeting = Meeting::new();
    let mut server = TheApplication::at(&meeting.address());
    is_told_at_once(&mut server, "none ever ran");

    let application = answering(&meeting.address(), nothing_open("1"));
    assert_eq!(ask(&mut server, &open()), Ok(nothing_open("1")));
    drop(application);

    let mut another = TheApplication::at(&meeting.address());
    is_told_at_once(&mut another, "the application was closed");
}

#[cfg(unix)]
#[test]
fn an_address_left_by_a_crash_is_taken_over() {
    let meeting = Meeting::new();
    let address = meeting.address();
    let folder = address.socket();
    std::fs::create_dir_all(folder.parent().expect("a folder")).expect("the folder is made");
    // Dropped, a listener of the standard library leaves its file behind, as a
    // process killed does.
    drop(std::os::unix::net::UnixListener::bind(address.socket()).expect("it is bound"));
    assert!(address.socket().exists(), "the fixture wants a file left");
    let mut server = TheApplication::at(&address);
    is_told_at_once(&mut server, "the application crashed");

    let _application = answering(&address, nothing_open("after"));

    assert_eq!(ask(&mut server, &open()), Ok(nothing_open("after")));
}

#[test]
fn a_second_application_finds_the_address_taken() {
    let meeting = Meeting::new();
    let address = meeting.address();
    let first = answering(&address, nothing_open("first"));
    let mut server = TheApplication::at(&address);

    let second = listen(&address, |_| {});
    assert!(
        matches!(second, Err(NotListening::Taken)),
        "two applications listen at one address"
    );
    drop(second);
    assert_eq!(ask(&mut server, &open()), Ok(nothing_open("first")));
    let mut another = TheApplication::at(&address);
    assert_eq!(ask(&mut another, &open()), Ok(nothing_open("first")));

    drop(first);
    let _later = answering(&address, nothing_open("later"));
    let said = ask(&mut server, &open());
    let said = match said {
        // The end of the first is learnt by asking it.
        Err(NoAnswer::Gone | NoAnswer::NotRunning) => ask(&mut server, &open()),
        said => said,
    };
    assert_eq!(said, Ok(nothing_open("later")));
}

/// An application of the test's own that reads one question, says those bytes
/// and is killed.
#[cfg(unix)]
fn killed_after_saying(address: &Address, bytes: &'static [u8]) -> thread::JoinHandle<()> {
    use std::io::{BufRead, BufReader, Write};

    let socket = address.socket();
    std::fs::create_dir_all(socket.parent().expect("a folder")).expect("the folder is made");
    let listener = std::os::unix::net::UnixListener::bind(&socket).expect("it is bound");
    thread::spawn(move || {
        let (stream, _) = listener.accept().expect("a server comes");
        let mut line = String::new();
        let mut reader = BufReader::new(stream);
        reader.read_line(&mut line).expect("a question comes");
        // One that hears enough of it goes away before the end.
        let _ = reader.get_mut().write_all(bytes);
    })
}

#[cfg(unix)]
#[test]
fn an_application_killed_in_the_middle_is_gone() {
    for (said, when) in [
        (&b""[..], "before its answer"),
        (&br#"{"done":{"report":{"told"#[..], "with half of it said"),
    ] {
        let meeting = Meeting::new();
        let killed = killed_after_saying(&meeting.address(), said);
        let mut server = TheApplication::at(&meeting.address());

        assert_eq!(
            ask(&mut server, &a_line_drawn()),
            Err(NoAnswer::Gone),
            "{when}"
        );
        killed.join().expect("it was asked");
        is_told_at_once(&mut server, when);
    }
}

#[cfg(unix)]
#[test]
fn words_nobody_reads_are_said_so() {
    let meeting = Meeting::new();
    let said = killed_after_saying(&meeting.address(), b"{\"mood\": \"good\"}\n");
    let mut server = TheApplication::at(&meeting.address());

    assert_eq!(ask(&mut server, &open()), Err(NoAnswer::Unreadable));
    said.join().expect("it was asked");
}

#[cfg(unix)]
#[test]
fn a_server_killed_in_the_middle_is_gone_and_the_next_one_is_heard() {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let meeting = Meeting::new();
    let address = meeting.address();
    let (_listening, heard) = keeping(&address);

    let mut killed = UnixStream::connect(address.socket()).expect("it is reached");
    killed.write_all(br#"{"open":{"ver"#).expect("half a line");
    drop(killed);
    let question = serde_json::to_string(&a_line_drawn()).expect("it is written");
    let mut waiting = UnixStream::connect(address.socket()).expect("it is reached");
    writeln!(waiting, "{question}").expect("a line");

    let mut asked = None;
    while asked.is_none() {
        let Heard { server, said } = next(&heard);
        match said {
            Said::Asked(question, reply) => asked = Some((server, question, reply)),
            Said::Gone => {}
            Said::CalledOff => panic!("nothing was called off"),
        }
    }
    let (server, arrived, reply) = asked.expect("a question");
    assert_eq!(written(&arrived), written(&a_line_drawn()));
    drop(waiting);
    loop {
        let heard = next(&heard);
        assert!(
            matches!(heard.said, Said::Gone),
            "half a question was asked"
        );
        if heard.server == server {
            break;
        }
    }
    reply.with(Answer::NotOpen { laid: false });

    let next_one = thread::spawn(move || ask(&mut TheApplication::at(&address), &open()));
    let (another, _, reply) = next_question(&heard);
    reply.with(nothing_open("still there"));
    assert_ne!(another, server);
    assert_eq!(
        next_one.join().expect("the server's side holds"),
        Ok(nothing_open("still there"))
    );
}

#[test]
fn a_command_called_off_is_told_once_and_its_answer_waited_for() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let no_longer_wanted = std::sync::Arc::new(AtomicBool::new(false));
    let address = meeting.address();
    let asked = thread::spawn({
        let no_longer_wanted = no_longer_wanted.clone();
        move || {
            let mut server = TheApplication::at(&address);
            let said = server.ask(&a_line_drawn(), &|| no_longer_wanted.load(Ordering::SeqCst));
            (said, ask(&mut server, &open()))
        }
    });
    let (server, _, reply) = next_question(&heard);
    assert!(
        heard.recv_timeout(Duration::from_millis(100)).is_err(),
        "something is said of a command still wanted"
    );

    no_longer_wanted.store(true, Ordering::SeqCst);

    let off = next(&heard);
    assert!(matches!(off.said, Said::CalledOff) && off.server == server);
    assert!(
        heard.recv_timeout(Duration::from_millis(200)).is_err(),
        "it is called off more than once"
    );
    reply.with(Answer::Refused("called off".to_string()));
    let (_, question, reply) = next_question(&heard);
    assert!(matches!(question, Question::Open { .. }));
    reply.with(nothing_open("2"));
    let (said, after) = asked.join().expect("the server's side holds");
    assert_eq!(said, Ok(Answer::Refused("called off".to_string())));
    assert_eq!(after, Ok(nothing_open("2")));
}

#[test]
fn two_servers_are_told_apart_and_neither_waits_for_the_other() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let address = meeting.address();
    let slow = thread::spawn({
        let address = address.clone();
        move || ask(&mut TheApplication::at(&address), &a_line_drawn())
    });
    let (first, _, not_yet) = next_question(&heard);

    let quick = thread::spawn(move || {
        let mut server = TheApplication::at(&address);
        [ask(&mut server, &open()), ask(&mut server, &open())]
    });
    let (second, _, reply) = next_question(&heard);
    reply.with(nothing_open("a"));
    let (again, _, reply) = next_question(&heard);
    reply.with(nothing_open("b"));

    let answers = quick.join().expect("the server's side holds");
    assert_eq!(answers, [Ok(nothing_open("a")), Ok(nothing_open("b"))]);
    assert_eq!(second, again, "one conversation changed its number");
    assert_ne!(first, second);
    let gone = next(&heard);
    assert!(matches!(gone.said, Said::Gone) && gone.server == second);
    not_yet.with(Answer::NotOpen { laid: false });
    let answered = slow.join().expect("the server's side holds");
    assert_eq!(answered, Ok(Answer::NotOpen { laid: false }));
}

#[cfg(unix)]
#[test]
fn the_address_is_reached_by_its_user_alone() {
    use std::os::unix::fs::PermissionsExt;

    for made_before in [false, true] {
        let meeting = Meeting::new();
        if made_before {
            let folder = meeting.of_the_address();
            std::fs::create_dir(&folder).expect("the folder is made");
            let wide = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(&folder, wide).expect("others may read it");
        }
        let address = meeting.address();
        let _application = answering(&address, nothing_open("1"));

        let socket = address.socket();
        let folder = socket.parent().expect("a folder");
        assert!(folder.starts_with(meeting.folder()), "{folder:?}");
        let mode = std::fs::metadata(folder)
            .expect("it is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "others get in, made before: {made_before}");
    }
}

#[cfg(unix)]
#[test]
fn an_address_too_long_for_the_system_is_nobody_s() {
    let meeting = Meeting::new();
    let address = Address::in_folder(&meeting.folder().join("a".repeat(200)));

    let refused = listen(&address, |_| {});

    assert!(matches!(refused, Err(NotListening::Failed(_))));
    is_told_at_once(&mut TheApplication::at(&address), "too long an address");
}

type Asked = Receiver<(Result<Answer, NoAnswer>, TheApplication)>;

/// Asks on a thread of its own, so that a question that hangs fails the test.
fn asking(mut server: TheApplication, question: Question, called_off: bool) -> Asked {
    let (sender, asked) = mpsc::channel();
    thread::spawn(move || {
        let said = server.ask(&question, &|| called_off);
        let _ = sender.send((said, server));
    });
    asked
}

fn said_to(asked: &Asked) -> (Result<Answer, NoAnswer>, TheApplication) {
    asked
        .recv_timeout(WITHIN)
        .expect("the question is never given up")
}

/// The next question, the servers that go meanwhile let go of.
fn next_question_of_any(heard: &Receiver<Heard>) -> (u64, Question, Reply) {
    loop {
        let Heard { server, said } = next(heard);
        match said {
            Said::Asked(question, reply) => return (server, question, reply),
            Said::Gone => {}
            Said::CalledOff => panic!("nothing was called off"),
        }
    }
}

#[test]
fn what_is_open_never_answered_is_given_up() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let server = TheApplication::at(&meeting.address()).waiting_at_most(Duration::from_secs(1));

    let asked = asking(server, open(), false);
    let (_, _, late) = next_question(&heard);
    let (said, server) = said_to(&asked);
    assert_eq!(said, Err(NoAnswer::Silent));
    late.with(nothing_open("too late"));

    let asked = asking(server, open(), false);
    let (_, _, reply) = next_question_of_any(&heard);
    reply.with(nothing_open("in time"));
    assert_eq!(said_to(&asked).0, Ok(nothing_open("in time")));
}

#[test]
fn what_is_open_is_called_off_while_it_is_waited_for() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let server = TheApplication::at(&meeting.address()).waiting_at_most(WITHIN * 10);

    let asked = asking(server, open(), true);

    assert_eq!(said_to(&asked).0, Err(NoAnswer::CalledOff));
    drop(heard);
}

#[test]
fn a_command_called_off_and_never_answered_is_given_up() {
    let meeting = Meeting::new();
    let (_listening, heard) = keeping(&meeting.address());
    let server = TheApplication::at(&meeting.address()).waiting_at_most(Duration::from_secs(1));

    let asked = asking(server, a_line_drawn(), true);
    let (_, _, _never) = next_question(&heard);

    assert_eq!(said_to(&asked).0, Err(NoAnswer::Silent));
}

/// Longer than any message of these tests that is not meant to be too long.
const AT_MOST: usize = 20_000;

fn is_too_long(said: Result<Answer, NoAnswer>, what: &str) {
    match said {
        Ok(Answer::Refused(said)) => assert!(said.contains("too long"), "{what}: {said}"),
        Ok(_) => panic!("{what} went through"),
        Err(why) => panic!("{what}: {why:?}"),
    }
}

#[test]
fn an_answer_too_long_becomes_a_refusal_and_the_conversation_goes_on() {
    let meeting = Meeting::new();
    let address = meeting.address().taking_messages_of_at_most(AT_MOST);
    let (_listening, heard) = keeping(&address);
    let mut server = TheApplication::at(&address);
    let mut spoke = Vec::new();
    for (what, report, file) in [
        ("pictures", a_report_with_pictures(), None),
        ("an export", Report::default(), Some(a_picture_of(AT_MOST))),
    ] {
        let asked = asking(server, a_line_drawn(), false);
        let (one, _, reply) = next_question(&heard);
        reply.with(Answer::Done {
            report,
            file,
            held: None,
            told: what_is_told(),
        });
        let (said, back) = said_to(&asked);
        is_too_long(said, what);

        let asked = asking(back, open(), false);
        let (other, _, reply) = next_question(&heard);
        reply.with(nothing_open("still there"));
        let (said, back) = said_to(&asked);
        assert_eq!(said, Ok(nothing_open("still there")), "after {what}");
        spoke.extend([one, other]);
        server = back;
    }
    spoke.dedup();
    assert_eq!(spoke.len(), 1, "another conversation was begun");
}

#[test]
fn a_question_too_long_is_refused_before_it_is_said() {
    let meeting = Meeting::new();
    let address = meeting.address().taking_messages_of_at_most(AT_MOST);
    let (_listening, heard) = keeping(&address);
    let Question::Do { command, .. } = a_line_drawn() else {
        panic!("a line is drawn by a command");
    };
    let question = given(&"a".repeat(AT_MOST), &command, None);

    let asked = asking(TheApplication::at(&address), question, false);
    let (said, server) = said_to(&asked);

    is_too_long(said, "a question");
    let asked = asking(server, open(), false);
    let (_, arrived, reply) = next_question_of_any(&heard);
    assert_eq!(written(&arrived), written(&open()), "it was said");
    reply.with(nothing_open("still there"));
    assert_eq!(said_to(&asked).0, Ok(nothing_open("still there")));
}

#[cfg(unix)]
#[test]
fn a_line_that_never_ends_ends_its_conversation_alone() {
    use std::io::{ErrorKind, Read, Write};
    use std::os::unix::net::UnixStream;

    static ENDLESS: [u8; 5 * AT_MOST] = [b'a'; 5 * AT_MOST];

    let meeting = Meeting::new();
    let address = meeting.address().taking_messages_of_at_most(AT_MOST);
    let (listening, heard) = keeping(&address);
    let mut endless = UnixStream::connect(address.socket()).expect("it is reached");
    endless.set_read_timeout(Some(WITHIN)).expect("a limit");
    endless.set_write_timeout(Some(WITHIN)).expect("a limit");
    // The other side goes away before the end of it.
    let _ = endless.write_all(&ENDLESS);
    let ended = endless.read_to_end(&mut Vec::new());
    let still_open = |error: &std::io::Error| {
        matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
    };
    assert!(
        !ended.as_ref().is_err_and(still_open),
        "it is still listened to"
    );

    let asked = asking(TheApplication::at(&address), open(), false);
    let (_, _, reply) = next_question_of_any(&heard);
    reply.with(nothing_open("still there"));
    assert_eq!(said_to(&asked).0, Ok(nothing_open("still there")));
    drop(listening);

    let meeting = Meeting::new();
    let address = meeting.address().taking_messages_of_at_most(AT_MOST);
    let said = killed_after_saying(&address, &ENDLESS);
    let asked = asking(TheApplication::at(&address), open(), false);
    assert_eq!(said_to(&asked).0, Err(NoAnswer::Unreadable));
    said.join().expect("it was asked");
}

#[cfg(target_os = "linux")]
#[test]
fn a_server_nobody_can_answer_any_more_is_let_go_of() {
    use std::io::Write;
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;

    let meeting = Meeting::new();
    let address = meeting.address();
    let (_listening, heard) = keeping(&address);
    let mut deaf = UnixStream::connect(address.socket()).expect("it is reached");
    deaf.shutdown(Shutdown::Read).expect("it reads no more");
    let question = serde_json::to_string(&a_line_drawn()).expect("it is written");
    writeln!(deaf, "{question}").expect("a line");
    let (server, _, reply) = next_question(&heard);

    reply.with(Answer::NotOpen { laid: false });

    let gone = next(&heard);
    assert!(matches!(gone.said, Said::Gone) && gone.server == server);
}
