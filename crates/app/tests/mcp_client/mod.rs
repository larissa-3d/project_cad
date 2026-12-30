//! A model's side of the wire: the application's own binary started with
//! `--mcp`, spoken to in newline-delimited JSON-RPC over its real stdin and
//! stdout.
//!
//! It never waits without a limit. An answer that does not come within the
//! time given fails the test, and the child is killed when the client is
//! dropped, so a process that opened a window instead of serving, or that hangs,
//! cannot outlive the test.

#![allow(dead_code)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const ANSWER_WITHIN: Duration = Duration::from_secs(30);
/// Longer than the longest a server may stay for its last picture.
const EXIT_WITHIN: Duration = Duration::from_secs(20);

pub struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    next_id: u64,
    pub every_line: Vec<String>,
    /// Kept for as long as the process runs in it.
    home: Option<Folder>,
}

impl Client {
    /// At a home of its own, so that it never meets the application whoever
    /// runs the tests may have open.
    pub fn start() -> Self {
        let home = Folder::new("a_home");
        let mut client = Self::start_at_home(home.path());
        client.home = Some(home);
        client
    }

    /// The same for a user whose home folder is `home`, and who told the system
    /// nothing else of where to keep things.
    pub fn start_at_home(home: &Path) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_larissa-3d"));
        command.env("HOME", home);
        for said_elsewhere in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_DOCUMENTS_DIR"] {
            command.env_remove(said_elsewhere);
        }
        Self::run(command.arg("--mcp"))
    }

    /// The same for a server of the test's own.
    pub fn run(command: &mut Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the application's binary starts");
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().expect("a piped stdout");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            stdin,
            lines,
            next_id: 0,
            every_line: Vec::new(),
            home: None,
        }
    }

    pub fn initialize(&mut self) -> Value {
        let answer = self.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "the-tests", "version": "0"},
            }),
        );
        self.tell("notifications/initialized", json!({}));
        answer
    }

    pub fn tell(&mut self, method: &str, params: Value) {
        let message = json!({"jsonrpc": "2.0", "method": method, "params": params});
        self.send(&message);
    }

    /// Asks and does not wait: the number the answer will carry.
    pub fn send_request(&mut self, method: &str, params: Value) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        id
    }

    /// Whether that request is answered in time, whatever else comes first.
    pub fn is_answered(&mut self, id: u64) -> bool {
        let deadline = Instant::now() + ANSWER_WITHIN;
        while let Ok(line) = self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            self.every_line.push(line.clone());
            let message: Value = serde_json::from_str(&line).unwrap_or_default();
            if message["id"] == json!(id) {
                return true;
            }
        }
        false
    }

    pub fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.send_request(method, params);
        let deadline = Instant::now() + ANSWER_WITHIN;
        loop {
            let line = self.line_before(deadline, method);
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if message["id"] == json!(id) {
                return message;
            }
        }
    }

    /// The `result` of a tool call, as it came.
    pub fn result(&mut self, tool: &str, arguments: Value) -> Value {
        let answer = self.ask("tools/call", json!({"name": tool, "arguments": arguments}));
        let result = answer["result"].clone();
        assert!(
            result.is_object(),
            "{tool} was answered with a protocol error rather than a result: {answer}"
        );
        result
    }

    /// The `result` of a tool call: `isError` and the text it carries.
    pub fn call(&mut self, tool: &str, arguments: Value) -> Called {
        let result = self.result(tool, arguments);
        let text = result["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n");
        Called {
            is_error: result["isError"].as_bool().unwrap_or(false),
            text,
        }
    }

    pub fn tools(&mut self) -> Vec<Value> {
        let answer = self.ask("tools/list", json!({}));
        answer["result"]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("tools/list has no list of tools: {answer}"))
            .clone()
    }

    /// Closes stdin and waits for the process to end; its success.
    pub fn close_and_wait(&mut self) -> bool {
        self.stdin = None;
        let deadline = Instant::now() + EXIT_WITHIN;
        loop {
            if let Some(status) = self.child.try_wait().expect("the child can be asked") {
                while let Ok(line) = self.lines.try_recv() {
                    self.every_line.push(line);
                }
                return status.success();
            }
            assert!(
                Instant::now() < deadline,
                "the process did not end within {EXIT_WITHIN:?} of its stdin being closed"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn send(&mut self, message: &Value) {
        let stdin = self.stdin.as_mut().expect("stdin is still open");
        writeln!(stdin, "{message}")
            .and_then(|()| stdin.flush())
            .unwrap_or_else(|error| {
                panic!("the server is gone before it could be told {message}: {error}")
            });
    }

    fn line_before(&mut self, deadline: Instant, waiting_for: &str) -> String {
        let left = deadline.saturating_duration_since(Instant::now());
        match self.lines.recv_timeout(left) {
            Ok(line) => {
                self.every_line.push(line.clone());
                line
            }
            Err(RecvTimeoutError::Timeout) => panic!(
                "no answer to {waiting_for} within {ANSWER_WITHIN:?}: the application did not \
                 serve over stdio (lines so far: {:?})",
                self.every_line
            ),
            Err(RecvTimeoutError::Disconnected) => panic!(
                "the application closed its stdout before it answered {waiting_for} (lines so \
                 far: {:?})",
                self.every_line
            ),
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Called {
    pub is_error: bool,
    pub text: String,
}

/// A folder of its own under the system's temporary one, emptied when dropped.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(test: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let path =
            std::env::temp_dir().join(format!("larissa-mcp-{test}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).expect("a temporary folder");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The one `.lpart` the folder holds.
    pub fn the_part(&self) -> PathBuf {
        let mut parts: Vec<PathBuf> = std::fs::read_dir(&self.0)
            .expect("the folder reads")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "lpart")
            })
            .collect();
        assert_eq!(
            parts.len(),
            1,
            "one part is expected in the folder: {parts:?}"
        );
        parts.remove(0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
