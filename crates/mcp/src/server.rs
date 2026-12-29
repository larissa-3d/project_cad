//! The protocol over stdin and stdout, and nothing else: what is asked goes to
//! a [`Session`], what it says comes back as the result of a tool.
//!
//! The commands are carried out on a thread of their own, one at a time and in
//! the order given, so that the conversation goes on while one computes: a ping
//! is answered, and a command cancelled before it is saved is not saved.
//!
//! Stdout carries the protocol alone. Nothing under [`serve`] prints.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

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

/// Answers a client on stdin and stdout until it closes them.
pub fn serve<F: Files + Folders + Send + 'static>(session: Session<F>) -> Result<(), ServeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (sender, given) = mpsc::channel();
    // Not waited for at the end: once the client is gone, what is under way is
    // called off before it is saved, and no one is there to answer.
    thread::Builder::new()
        .stack_size(ROOM_TO_COMPUTE)
        .spawn(move || carry_out_in_turn(session, &given))?;
    runtime.block_on(async {
        let running = match Served(sender).serve(rmcp::transport::stdio()).await {
            Ok(running) => running,
            Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
            Err(error) => return Err(ServeError::Opening(Box::new(error))),
        };
        match running.waiting().await? {
            QuitReason::JoinError(error) => Err(error.into()),
            _ => Ok(()),
        }
    })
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
            Ok(report) => {
                let said = serde_json::to_value(&report)
                    .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
                CallToolResult::structured(said)
            }
            Err(refusal) => CallToolResult::error(vec![ContentBlock::text(refusal.to_string())]),
        };
        Ok(result.into())
    }
}

fn listed(tool: Tool) -> rmcp::model::Tool {
    rmcp::model::Tool::new(tool.name, tool.description, tool.input_schema)
}
