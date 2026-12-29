//! While a command runs the server still listens: it answers a ping, and a
//! command cancelled before it is saved leaves the part and its file alone. The
//! commands of a session are carried out one at a time, in the order given.
//!
//! No command is slow here, nothing depends on how fast the machine is: the
//! part's file is put aside and a named pipe takes its place, so the command
//! that reads it waits until the test writes the bytes. The file is back in its
//! place before they are written, for whatever the command reads next. Named
//! pipes are Unix's.
//!
//! - `a_ping_is_answered_while_a_command_runs`
//! - `a_command_cancelled_while_it_runs_leaves_the_part_and_its_file_alone`
//! - `commands_given_while_one_runs_wait_their_turn`

#![cfg(unix)]

mod mcp_client;

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use mcp_client::{Client, Folder};
use serde_json::{Value, json};

const HELD_WITHIN: Duration = Duration::from_secs(30);

/// A server on a part with an empty sketch, and that part's file.
fn at_work(folder: &Folder) -> (Client, PathBuf) {
    let mut client = Client::start();
    client.initialize();
    let named = json!({"name": "Bracket", "folder": folder.path()});
    for (tool, arguments) in [
        ("create_part", named),
        ("start_sketch", json!({"plane": "xy"})),
    ] {
        let called = client.call(tool, arguments);
        assert!(!called.is_error, "{tool} was refused: {}", called.text);
    }
    let file = folder.the_part();
    (client, file)
}

fn a_line_at(y: f64) -> Value {
    json!({
        "name": "draw_line",
        "arguments": {"sketch": 1, "from": {"x": 5, "y": y}, "to": {"x": 30, "y": y}},
    })
}

fn lines_drawn(client: &mut Client) -> usize {
    let called = client.call("describe_sketch", json!({"sketch": 1}));
    assert!(!called.is_error, "{}", called.text);
    let told: Value = serde_json::from_str(&called.text).expect("JSON");
    told["answer"]["lines"]
        .as_array()
        .expect("a list of lines")
        .len()
}

/// A command stopped on the reading of the part's file.
struct Held {
    pipe: File,
    file: PathBuf,
    aside: PathBuf,
    bytes: Vec<u8>,
    id: u64,
}

impl Held {
    fn on(client: &mut Client, file: &PathBuf, call: Value) -> Self {
        let bytes = std::fs::read(file).expect("the part's file");
        let aside = file.with_extension("aside");
        std::fs::rename(file, &aside).expect("the file is put aside");
        let made = std::process::Command::new("mkfifo")
            .arg(file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "no named pipe was made");
        let id = client.send_request("tools/call", call);
        let (sender, opened) = mpsc::channel();
        let there = file.clone();
        // Opening it to write waits for the server to open it to read.
        std::thread::spawn(move || sender.send(OpenOptions::new().write(true).open(there)));
        let pipe = opened
            .recv_timeout(HELD_WITHIN)
            .expect("the command never read the part's file")
            .expect("the pipe opens");
        Self {
            pipe,
            file: file.clone(),
            aside,
            bytes,
            id,
        }
    }

    fn let_go(mut self) {
        std::fs::rename(&self.aside, &self.file).expect("the file is back in its place");
        self.pipe.write_all(&self.bytes).expect("the bytes go");
    }
}

#[test]
fn a_ping_is_answered_while_a_command_runs() {
    let folder = Folder::new("a_ping_is_answered");
    let (mut client, file) = at_work(&folder);
    let held = Held::on(&mut client, &file, a_line_at(5.0));

    let ping = client.send_request("ping", json!({}));

    assert!(
        client.is_answered(ping),
        "no answer to a ping while a command runs"
    );
    let command = held.id;
    held.let_go();
    assert!(client.is_answered(command), "the command is never answered");
    assert_eq!(lines_drawn(&mut client), 1);
}

#[test]
fn a_command_cancelled_while_it_runs_leaves_the_part_and_its_file_alone() {
    let folder = Folder::new("a_command_is_cancelled");
    let (mut client, file) = at_work(&folder);
    let before = std::fs::read(&file).expect("the part's file");
    let held = Held::on(&mut client, &file, a_line_at(5.0));

    client.tell(
        "notifications/cancelled",
        json!({"requestId": held.id, "reason": "the user stopped it"}),
    );
    // Messages are read in order: a ping answered is a cancellation read. That
    // one is answered at all is another test's to say.
    let ping = client.send_request("ping", json!({}));
    client.is_answered(ping);
    held.let_go();

    assert_eq!(
        lines_drawn(&mut client),
        0,
        "the command cancelled was kept"
    );
    assert!(
        std::fs::read(&file).expect("the part's file") == before,
        "the command cancelled was saved"
    );
    let next = client.call("draw_line", a_line_at(9.0)["arguments"].clone());
    assert!(!next.is_error, "{}", next.text);
    assert_eq!(lines_drawn(&mut client), 1);
}

#[test]
fn commands_given_while_one_runs_wait_their_turn() {
    let folder = Folder::new("commands_wait_their_turn");
    let (mut client, file) = at_work(&folder);
    let held = Held::on(&mut client, &file, a_line_at(5.0));
    let undone = json!({"name": "undo", "arguments": {}});
    let second = client.send_request("tools/call", undone);
    let third = client.send_request("tools/call", a_line_at(9.0));

    held.let_go();

    assert!(client.is_answered(second) && client.is_answered(third));
    let called = client.call("describe_sketch", json!({"sketch": 1}));
    let told: Value = serde_json::from_str(&called.text).expect("JSON");
    let ends: Vec<&Value> = told["answer"]["points"]
        .as_array()
        .expect("a list of points")
        .iter()
        .filter(|point| point["name"] != "origin")
        .map(|point| &point["y"])
        .collect();
    assert_eq!(ends, [&json!(9.0), &json!(9.0)], "{told}");
}
