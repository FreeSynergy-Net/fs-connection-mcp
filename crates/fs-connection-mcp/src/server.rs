//! Pattern: Adapter – MCP tool <-> module command: the `rmcp` handler that shows the gate's answers as MCP results.

use std::borrow::Cow;
use std::sync::Arc;

use rmcp::ErrorData;
use rmcp::ServiceExt;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::{Map, Value, json};

use crate::actor::AiActor;
use crate::command::{CommandSpec, ParamKind};
use crate::entry::Failure;
use crate::gate::McpGate;
use crate::names::CommandKey;
use crate::outcome::Arguments;
use crate::refusal::{Refusal, RefusalCode};

/// The handler for ONE actor.
#[derive(Clone)]
pub struct RmcpServer {
    gate: Arc<McpGate>,
    actor: AiActor,
}

impl RmcpServer {
    #[must_use]
    pub fn new(gate: Arc<McpGate>, actor: AiActor) -> Self {
        Self { gate, actor }
    }
}

/// The JSON schema of a command's parameters (the types come from the declaration).
fn input_schema(spec: &CommandSpec) -> Map<String, Value> {
    let mut props = Map::new();
    for p in spec.params() {
        let t = match p.kind() {
            ParamKind::Text => "string",
            ParamKind::Number => "number",
            ParamKind::Flag => "boolean",
        };
        props.insert(p.name().as_str().to_owned(), json!({ "type": t }));
    }
    let mut schema = Map::new();
    schema.insert("type".into(), json!("object"));
    schema.insert("properties".into(), Value::Object(props));
    schema
}

/// A refusal is a tool error with its code, never a protocol error.
fn refusal_result(r: &Refusal) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(r.code().as_str())])
}

// The `async fn` shape is the trait's; the gate is synchronous, so nothing awaits.
#[allow(clippy::unused_async_trait_impl)]
impl ServerHandler for RmcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }

    #[allow(clippy::field_reassign_with_default)]
    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let specs = self
            .gate
            .list_tools(&self.actor)
            .map_err(|r| ErrorData::internal_error(Cow::Borrowed(r.code().as_str()), None))?;
        // The description is the NAME of the help text; the text module turns it into words, not this crate.
        let tools = specs
            .iter()
            .map(|s| {
                Tool::new(
                    s.key().as_str().to_owned(),
                    s.help().as_str().to_owned(),
                    input_schema(s),
                )
            })
            .collect();
        // `ListToolsResult` is `#[non_exhaustive]`: rmcp offers no constructor with the tools, so the field is set after `default()`.
        let mut result = ListToolsResult::default();
        result.tools = tools;
        Ok(result)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let refused = |code| Ok(refusal_result(&Refusal::new(code)).into());
        let Ok(key) = CommandKey::parse(&request.name) else {
            return refused(RefusalCode::UNKNOWN_COMMAND);
        };
        let Some(arguments) = Arguments::from_wire(request.arguments.unwrap_or_default()) else {
            return refused(RefusalCode::BAD_ARGUMENTS);
        };
        match self.gate.call_tool(&self.actor, &key, &arguments) {
            Ok(outcome) => Ok(CallToolResult::success(vec![ContentBlock::text(
                outcome.to_json().to_string(),
            )])
            .into()),
            Err(r) => Ok(refusal_result(&r).into()),
        }
    }
}

/// Serves the handler over stdin/stdout until the client ends.
///
/// # Errors
/// [`Failure`] `serve-failed` when the runtime or the protocol failed.
pub fn serve_stdio(gate: Arc<McpGate>, actor: AiActor) -> Result<(), Failure> {
    let failed = || Failure::new(RefusalCode::SERVE_FAILED, 1);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| failed())?;
    runtime.block_on(async move {
        let service = RmcpServer::new(gate, actor)
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|_| failed())?;
        service.waiting().await.map(|_| ()).map_err(|_| failed())
    })
}
