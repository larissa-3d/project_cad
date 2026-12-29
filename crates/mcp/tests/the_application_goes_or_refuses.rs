//! Slice 2 of #1369: the application answers and does not do what is asked,
//! or does not answer. What the model is told is true, and nothing is done
//! twice.
//!
//! ```text
//! pub enum NoAnswer {
//!     NotRunning,    // nothing was given to it: the file is worked on
//!     Gone,          // it was asked, and went away with no answer
//!     Unreadable,    // it answered in words this build does not read
//!     Silent,        // it runs, and did not answer within the time a question is given
//!     CalledOff,     // the command was called off before what is open was answered
//! }
//! pub enum Busy {   // Copy, `Busy::ALL`; what the user is in the middle of
//!     Dragging, Drawing, TypingAValue, InAPanel, ReopeningAStep, AtAnEarlierStep,
//!     InADialog,    // of the system's, which holds the whole window: "... a dialog is open"
//! }
//! Question::Open { version, stopped }   // whether the user stopped this session
//! Refusal::UserBusy(Busy)        // "... try again"
//! Refusal::ChangedMeanwhile      // the user kept changing the part: "... try again"
//! Refusal::Stopped               // "the user stopped you ..."
//! impl From<Refusal> for Answer  // the sentence, as the application hands it over
//! ```
//!
//! - other builds — `another_version_is_refused_with_what_to_do`,
//!   `an_answer_nobody_reads_is_another_version`
//! - gone in the middle of a change: not said done, not said undone, not done
//!   again, and the next command goes on with the file —
//!   `an_application_gone_in_the_middle_of_a_change_leaves_it_unknown`
//! - gone in the middle of a look, which can be done again —
//!   `an_application_gone_in_the_middle_of_a_look_leaves_the_file_to_tell`
//! - busy: the reason reaches the model, nothing is done, and the file is no way
//!   round — `what_the_user_is_doing_reaches_the_model`
//! - stopped — `once_stopped_nothing_changes_and_reads_are_answered`,
//!   `stopped_while_a_command_computes_on_a_file_nothing_is_written`,
//!   `stopped_stays_stopped_when_the_application_goes`
//! - a stop is of the session: it tells the application it finds next, and only
//!   the user, who lets it go on there, lifts it. Learnt from what is open or
//!   from a command refused — `a_stop_is_told_to_the_application_started_after`
//! - no answer to what is open, or called off before it: refused, nothing is
//!   given nor written — `with_no_word_of_what_is_open_nothing_is_done`
//! - no answer to a change: as one gone in the middle of it —
//!   `a_change_with_no_answer_in_time_is_not_known_to_be_done`
//! - cancelled by the client — `a_command_cancelled_is_called_off_over_there`

mod a_model_at_work;
mod an_application_running;

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use a_model_at_work::copies::a_short_line;
use a_model_at_work::matter::{a_block, a_rectangle};
use a_model_at_work::{Model, line};
use an_application_running::{
    AnApplication, Next, VERSION, done_where, in_a_file, on_the_screen, says, sentence,
};
use larissa_mcp::{Answer, Busy, Command, NoAnswer, Question, Refusal, RunningApplication};
use serde_json::json;

fn a_line() -> serde_json::Value {
    line((0.0, 50.0), (30.0, 50.0))
}

#[test]
fn another_version_is_refused_with_what_to_do() {
    let made = a_short_line();
    for (mut model, application) in [on_the_screen(&made), in_a_file(&made)] {
        let writes = made.disk.writes();
        application.window().version = "2.5.0".to_string();

        for (name, arguments) in [("draw_line", a_line()), ("open_part", json!({}))] {
            let said = sentence(&mut model, name, arguments);
            says(&said, &[VERSION, "2.5.0", "restart", "Claude Code"]);
        }

        assert_eq!(application.given(), [""; 0], "it was given a command");
        assert_eq!(made.disk.writes(), writes, "a file was written");
        application.window().version = VERSION.to_string();
        model.done("describe_part", json!({}));
    }
}

#[test]
fn an_answer_nobody_reads_is_another_version() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    let bytes = made.disk_bytes();
    application.window().is_unreadable = true;

    let said = sentence(&mut model, "draw_line", a_line());

    says(&said, &["version", "restart", "Claude Code"]);
    assert_eq!(made.disk_bytes(), bytes);
}

#[test]
fn an_application_gone_in_the_middle_of_a_change_leaves_it_unknown() {
    for gone in [Next::GoneBefore, Next::GoneOnceDone] {
        let made = a_rectangle();
        let (mut model, application) = on_the_screen(&made);
        let writes = made.disk.writes();
        application.window().next = Some(gone);
        let raise = json!({"sketch": 1, "distance": 10.0, "mode": "add"});

        let said = sentence(&mut model, "extrude", raise);

        says(&said, &["application", "not known", "read_part"]);
        assert_eq!(application.given(), ["extrude"], "given again");
        assert_eq!(made.disk.writes(), writes, "done again, in the file");
        let told = model.done("describe_part", json!({}));
        assert_eq!(done_where(&told), "in the file");
        let steps = told.answer.expect("the part")["steps"].clone();
        assert_eq!(steps.as_array().expect("steps").len(), 2);
        model.done("draw_line", a_line());
        assert_eq!(made.steps_in_the_file().len(), 3);
    }
}

#[test]
fn an_application_gone_in_the_middle_of_a_look_leaves_the_file_to_tell() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    application.window().next = Some(Next::GoneBefore);

    let told = model.done("describe_sketch", json!({"sketch": 1}));

    assert_eq!(done_where(&told), "in the file");
    let answer = told.answer.expect("the sketch");
    assert_eq!(answer["lines"].as_array().expect("lines").len(), 1);
}

#[test]
fn what_the_user_is_doing_reaches_the_model() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    let (bytes, steps) = (made.disk_bytes(), application.steps());
    let busy = Busy::ALL.into_iter().map(Refusal::UserBusy);
    let mut told = HashSet::new();
    for refusal in busy.chain([Refusal::ChangedMeanwhile]) {
        let expected = refusal.to_string();
        application.window().next = Some(Next::Refused(refusal));

        let said = sentence(&mut model, "draw_line", a_line());

        assert_eq!(said, expected);
        says(&said, &["user", "try again"]);
        assert!(told.insert(said.clone()), "said of two things: {said}");
    }
    assert!(told.len() >= 8, "{told:?}");
    assert_eq!(made.disk_bytes(), bytes, "done in the file instead");
    assert_eq!(application.steps(), steps);
    model.done("draw_line", a_line());
}

/// Commands that change a part or write a file, exports included.
fn whatever_changes() -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("draw_line", a_line()),
        (
            "extrude",
            json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
        ),
        ("set_variable", json!({"name": "width", "value": 5.0})),
        ("save_section", json!({"plane": "xy"})),
        ("undo", json!({})),
        ("compact_history", json!({})),
        ("create_part", json!({"name": "Other"})),
        ("export_step", json!({"path": "/exports/b.step"})),
    ]
}

fn whatever_looks(model: &Model) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("read_part", json!({})),
        ("look_at_part", json!({"views": ["top"]})),
        ("describe_part", json!({})),
        ("describe_sketch", json!({"sketch": 1})),
        ("measure", json!({"of": ["edge 1"]})),
        ("list_parts", json!({})),
        ("open_part", json!({"path": model.path()})),
    ]
}

#[test]
fn once_stopped_nothing_changes_and_reads_are_answered() {
    let made = a_block();
    for (mut model, application) in [on_the_screen(&made), in_a_file(&made)] {
        let (bytes, writes) = (made.disk_bytes(), made.disk.writes());
        application.window().is_stopped = true;

        for (name, arguments) in whatever_changes() {
            let said = sentence(&mut model, name, arguments);
            says(&said, &["the user stopped you"]);
        }
        for (name, arguments) in whatever_looks(&made) {
            model.done(name, arguments);
        }

        assert_eq!(made.disk.writes(), writes, "a file was written");
        assert_eq!(made.disk_bytes(), bytes);
        if application.window().screen.is_some() {
            assert_eq!(application.steps().len(), 3, "the screen changed");
        }
        application.window().is_stopped = false;
        let undone = model.done("undo", json!({}));
        assert_eq!(undone.answer.expect("it is told")["steps_in_effect"], 2);
        model.done("redo", json!({}));
    }
}

#[test]
fn stopped_while_a_command_computes_on_a_file_nothing_is_written() {
    let made = a_rectangle();
    let (mut model, application) = in_a_file(&made);
    let bytes = made.disk_bytes();
    application.before_question(2, |window| window.is_stopped = true);

    let raise = json!({"sketch": 1, "distance": 10.0, "mode": "add"});
    let said = sentence(&mut model, "extrude", raise);

    says(&said, &["the user stopped you"]);
    assert_eq!(made.disk_bytes(), bytes);
}

#[test]
fn stopped_stays_stopped_when_the_application_goes() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    application.window().is_stopped = true;
    sentence(&mut model, "draw_line", a_line());
    application.quits(&made.disk);
    let bytes = made.disk_bytes();

    let said = sentence(&mut model, "draw_line", a_line());

    says(&said, &["the user stopped you"]);
    assert_eq!(made.disk_bytes(), bytes);
    model.done("describe_part", json!({}));
}

/// The client cancels as the application starts on the command.
struct CancelledOnTheWay {
    application: AnApplication,
    is_cancelled: Arc<AtomicBool>,
}

impl RunningApplication for CancelledOnTheWay {
    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer> {
        if matches!(question, Question::Do { .. }) {
            assert!(!called_off(), "called off before it was");
            self.is_cancelled.store(true, Ordering::SeqCst);
        }
        self.application.ask(question, called_off)
    }
}

#[test]
fn a_command_cancelled_is_called_off_over_there() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    application.shows(made.path(), made.in_the_file());
    let is_cancelled = Arc::new(AtomicBool::new(false));
    let on_the_way = CancelledOnTheWay {
        application: application.clone(),
        is_cancelled: is_cancelled.clone(),
    };
    let mut session = Model::session_on(&made.disk).with_application(on_the_way, VERSION);
    let command = |name, arguments| Command::read(name, arguments).expect("read");
    session
        .carry_out(command("open_part", json!({"path": made.path()})))
        .expect("it opens");
    let bytes = made.disk_bytes();

    let answered = session.carry_out_unless(
        move || is_cancelled.load(Ordering::SeqCst),
        command("draw_line", a_line()),
    );

    let said = answered.expect_err("it was carried out").to_string();
    says(&said, &["cancelled"]);
    assert_eq!(application.steps().len(), 2);
    assert_eq!(made.disk_bytes(), bytes);
}

#[test]
fn a_stop_is_told_to_the_application_started_after() {
    for learnt_from_a_refusal in [false, true] {
        let made = a_short_line();
        let (mut model, application) = on_the_screen(&made);
        match learnt_from_a_refusal {
            true => application.window().next = Some(Next::Refused(Refusal::Stopped)),
            false => application.window().is_stopped = true,
        }
        sentence(&mut model, "draw_line", a_line());
        application.quits(&made.disk);
        let bytes = made.disk_bytes();
        let in_the_file = sentence(&mut model, "draw_line", a_line());
        application.starts_again_on(made.path(), &made.disk);

        let on_the_screen = sentence(&mut model, "draw_line", a_line());

        for said in [in_the_file, on_the_screen] {
            says(&said, &["the user stopped you"]);
        }
        assert!(
            application.window().is_stopped,
            "it was not told of the stop, learnt from a refusal: {learnt_from_a_refusal}"
        );
        assert_eq!(made.disk_bytes(), bytes);
        assert_eq!(application.steps().len(), 2);
        model.done("describe_part", json!({}));

        application.window().is_stopped = false;
        let drawn = model.done("draw_line", a_line());
        assert_eq!(done_where(&drawn), "on the screen");
        assert_eq!(application.steps().len(), 3);
    }
}

#[test]
fn with_no_word_of_what_is_open_nothing_is_done() {
    let made = a_short_line();
    for (mut model, application) in [on_the_screen(&made), in_a_file(&made)] {
        let writes = made.disk.writes();
        for (instead, words) in [
            (
                NoAnswer::Silent,
                &["application", "does not answer", "try again"][..],
            ),
            (NoAnswer::CalledOff, &["cancelled"][..]),
        ] {
            application.window().says_nothing = Some(instead);

            let said = sentence(&mut model, "draw_line", a_line());

            says(&said, words);
            assert_eq!(application.given(), [""; 0], "{instead:?}: it was given");
            assert_eq!(made.disk.writes(), writes, "{instead:?}: it was written");
        }
        application.window().says_nothing = None;
        model.done("describe_part", json!({}));
    }
}

#[test]
fn a_change_with_no_answer_in_time_is_not_known_to_be_done() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    let writes = made.disk.writes();
    application.window().next = Some(Next::SilentOnceDone);

    let said = sentence(&mut model, "draw_line", a_line());

    says(&said, &["application", "not known", "read_part"]);
    assert_eq!(application.given(), ["draw_line"], "given again");
    assert_eq!(made.disk.writes(), writes, "done again, in the file");
    assert_eq!(application.steps().len(), 3);
}
