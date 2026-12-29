//! The protocol over stdin and stdout, and nothing else: what is asked goes to
//! a [`Session`], what it says comes back as the result of a tool.
//!
//! Stdout carries the protocol alone. Nothing under [`serve`] prints.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, PoisonError};

use larissa_part::{Files, Folders};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::{QuitReason, RequestContext, ServerInitializeError};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::Value;

use crate::command::{Command, Tool};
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

/// Answers a client on stdin and stdout until it closes them.
pub fn serve<F: Files + Folders + Send + 'static>(session: Session<F>) -> Result<(), ServeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let served = Served(Mutex::new(session));
        let running = match served.serve(rmcp::transport::stdio()).await {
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

struct Served<F>(Mutex<Session<F>>);

impl<F: Files + Folders> Served<F> {
    /// A command that panics was working on a copy: the session behind the
    /// lock is whole, and the client is answered rather than left waiting.
    fn answer(&self, request: CallToolRequestParams) -> Result<Report, Refusal> {
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let command = Command::read(&request.name, arguments)?;
        let mut session = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        catch_unwind(AssertUnwindSafe(|| session.carry_out(command)))
            .unwrap_or(Err(Refusal::Crashed))
    }
}

impl<F: Files + Folders + Send + 'static> ServerHandler for Served<F> {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("larissa-3d", env!("CARGO_PKG_VERSION")))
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
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let result = match self.answer(request) {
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
