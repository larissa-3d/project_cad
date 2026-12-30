//! The protocol over stdin and stdout, and nothing else: what is asked goes to
//! a [`Session`], what it says comes back as the result of a tool.
//!
//! The commands are carried out on a thread of their own, one at a time and in
//! the order given, so that the conversation goes on while one computes: a ping
//! is answered, and a command cancelled before it is saved is not saved.
//!
//! Stdout carries the protocol alone. Nothing under [`serve`] prints.

use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, TryLockError};
use std::thread;
use std::time::Duration;

use larissa_part::{Files, Folders};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::{QuitReason, RequestContext, ServerInitializeError};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::Value;
use tokio::sync::oneshot;

use crate::command::{Command, Tool};
use crate::content;
use crate::instructions::instructions;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    #[error("the server could not start: {0}")]
    Runtime(#[from] std::io::Error),
    #[error("the client did not open the conversation: {0}")]
    Opening(Box<ServerInitializeError>),
    #[error("the conversation broke off: {0}")]
    BrokenOff(#[from] tokio::task::JoinError),
}

/// What the main thread has elsewhere, in bytes, where a thread left to itself
/// gets a quarter of it: a part is computed as deep here as in the application.
const ROOM_TO_COMPUTE: usize = 8 * 1024 * 1024;

/// How long the end waits for the thread of the commands, which takes the
/// picture of the part it leaves and lets go of the graphics processor before
/// the process does. One still computing is left to it, its command being called
/// off.
const TIME_TO_LET_GO: Duration = Duration::from_secs(2);

/// How much longer it waits when that thread is drawing by then: the graphics
/// library crashes when the process ends under it. A part whose picture takes
/// longer still goes without one, its file being replaced whole or not at all.
const TIME_TO_DRAW: Duration = Duration::from_secs(8);

/// Answers a client on stdin and stdout until it closes them.
pub fn serve<F: Files + Folders + Send + 'static>(session: Session<F>) -> Result<(), ServeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (sender, given) = mpsc::channel();
    let (ending, ended) = mpsc::channel::<()>();
    let drawing = Arc::new(Mutex::new(()));
    let session = session.drawing_under(Arc::clone(&drawing));
    thread::Builder::new()
        .stack_size(ROOM_TO_COMPUTE)
        .spawn(move || {
            carry_out_in_turn(session, &given);
            drop(ending);
        })?;
    let served = runtime.block_on(async {
        let running = match Served(sender).serve(rmcp::transport::stdio()).await {
            Ok(running) => running,
            Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
            Err(error) => return Err(ServeError::Opening(Box::new(error))),
        };
        match running.waiting().await? {
            QuitReason::JoinError(error) => Err(error.into()),
            _ => Ok(()),
        }
    });
    // What it still holds is what the thread waits on for more commands.
    drop(runtime);
    wait_for_the_end(&ended, &drawing);
    served
}

fn wait_for_the_end(ended: &Receiver<()>, drawing: &Mutex<()>) {
    if ended.recv_timeout(TIME_TO_LET_GO) != Err(RecvTimeoutError::Timeout) {
        return;
    }
    match drawing.try_lock() {
        Err(TryLockError::WouldBlock) => {
            let _ = ended.recv_timeout(TIME_TO_DRAW);
        }
        // Kept locked: nothing begins to draw while the process ends.
        Ok(nothing_drawn) => mem::forget(nothing_drawn),
        Err(TryLockError::Poisoned(panicked)) => mem::forget(panicked.into_inner()),
    }
}

/// A command waiting its turn, and where its answer goes.
struct Given {
    command: Command,
    called_off: Box<dyn Fn() -> bool + Send>,
    answer: oneshot::Sender<Result<Report, Refusal>>,
}

/// A command that panics was working on a copy: the session is whole, and the
/// client is answered rather than left waiting.
fn carry_out_in_turn<F: Files + Folders>(mut session: Session<F>, given: &Receiver<Given>) {
    for Given {
        command,
        called_off,
        answer,
    } in given
    {
        let carried_out = AssertUnwindSafe(|| session.carry_out_unless(called_off, command));
        let said = catch_unwind(carried_out).unwrap_or(Err(Refusal::Crashed));
        // Nobody waits any longer once the conversation is over.
        let _ = answer.send(said);
    }
    let _ = catch_unwind(AssertUnwindSafe(|| session.leave()));
}

struct Served(Sender<Given>);

impl Served {
    /// Nothing is waited for before the command is handed over: that is what
    /// keeps the commands in the order they were given.
    async fn answer(
        &self,
        request: CallToolRequestParams,
        called_off: impl Fn() -> bool + Send + 'static,
    ) -> Result<Report, Refusal> {
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let command = Command::read(&request.name, arguments)?;
        let (answer, answered) = oneshot::channel();
        let given = Given {
            command,
            called_off: Box::new(called_off),
            answer,
        };
        self.0.send(given).map_err(|_| Refusal::Crashed)?;
        answered.await.unwrap_or(Err(Refusal::Crashed))
    }
}

impl ServerHandler for Served {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("larissa-3d", env!("CARGO_PKG_VERSION")))
            .with_instructions(instructions())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = Command::tools().into_iter().map(listed).collect();
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let result = match self
            .answer(request, move || context.ct.is_cancelled())
            .await
        {
            Ok(report) => content::of(report)?,
            Err(refusal) => CallToolResult::error(vec![ContentBlock::text(refusal.to_string())]),
        };
        Ok(result.into())
    }
}

fn listed(tool: Tool) -> rmcp::model::Tool {
    rmcp::model::Tool::new(tool.name, tool.description, tool.input_schema)
}
