use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use larissa_mcp::{Answer, Question};
use serde_json::json;

use super::*;
use crate::ports::models::{Heard, Reply, Said};

const ONE: u64 = 1;
const ANOTHER: u64 = 2;

fn a_circle() -> Command {
    let circle = json!({"sketch": 1, "center": {"x": 0.0, "y": 0.0}, "radius": 5.0});
    Command::read("draw_circle", circle).expect("it is read")
}

fn gives(callers: &Arc<Callers>, server: u64, command: Command) -> Receiver<Answer> {
    let (sender, answer) = channel();
    let asked = Question::Do {
        path: PathBuf::from("/parts/Bloc.lpart"),
        command,
        held: None,
        laid: false,
        told: None,
    };
    let reply = Reply::by(move |answer| drop(sender.send(answer)));
    let said = Said::Asked(asked, reply);
    callers.hear(Heard { server, said }, &egui::Context::default());
    answer
}

fn is_refused(callers: &Callers, server: u64, times: usize) {
    for _ in 0..times {
        let refusal = Refusal::NothingDrawn;
        callers.counts(Holder(server), &a_circle(), refusal, Why::Other);
    }
}

fn said(answer: &Receiver<Answer>) -> Option<String> {
    let answer = answer.try_recv().ok()?;
    Some(serde_json::to_string(&answer).expect("it is written"))
}

#[test]
fn what_a_model_gave_already_is_refused_as_it_is_blocked() {
    let callers = Arc::new(Callers::default());
    let looks = Command::read("describe_part", json!({})).expect("it is read");
    let changes = [(); 2].map(|()| gives(&callers, ONE, a_circle()));
    let look = gives(&callers, ONE, looks);
    let of_another = gives(&callers, ANOTHER, a_circle());

    is_refused(&callers, ONE, 2);
    assert!(changes.iter().all(|given| said(given).is_none()));
    is_refused(&callers, ONE, 1);

    for given in changes {
        let said = said(&given).expect("it is answered");
        assert!(said.contains("you are blocked"), "{said}");
    }
    assert_eq!(said(&look), None, "to look is let go on");
    assert_eq!(said(&of_another), None, "the other is refused nothing");
    let since = gives(&callers, ONE, a_circle());
    assert!(said(&since).is_some_and(|said| said.contains("you are blocked")));
}

#[test]
fn one_let_go_on_leaves_the_other_blocked() {
    let callers = Arc::new(Callers::default());
    for server in [ONE, ANOTHER] {
        gives(&callers, server, a_circle());
        is_refused(&callers, server, 3);
    }
    assert_eq!(callers.blocked().len(), 2);

    callers.let_one_go_on(Holder(ONE));

    assert_eq!(callers.blocked(), [(Holder(ANOTHER), Why::Other)]);
    assert!(callers.is_at_work(ONE) && !callers.is_at_work(ANOTHER));
}
