//! Pattern: Adapter – the local port `Entry` (a copy of the starter's `McpEntry`; M1b binds the real trait) and the gate as its implementation.

use std::sync::Arc;

use crate::actor::{AiActor, Voucher};
use crate::gate::McpGate;
use crate::names::ActorName;
use crate::refusal::RefusalCode;
use crate::server::serve_stdio;

/// The entry ended with a code and an exit status (2 = wrong words, 1 = otherwise).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    code: RefusalCode,
    exit: u8,
}

impl Failure {
    #[must_use]
    pub fn new(code: RefusalCode, exit: u8) -> Self {
        Self { code, exit }
    }
    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.code
    }
    #[must_use]
    pub fn exit(&self) -> u8 {
        self.exit
    }
}

/// Pattern: Port – serves MCP over stdio for one actor (the same shape as `McpEntry` of fs-kernel-starter).
pub trait Entry {
    /// Serves MCP for `actor`; returns when the client ends.
    ///
    /// # Errors
    /// The entry's [`Failure`] (switched off, ...).
    fn serve_mcp(&self, actor: &ActorName) -> Result<(), Failure>;
}

/// The gate plus the person who started the process, as the entry of the starter word `mcp --as <actor>`.
pub struct McpEntryGate {
    gate: Arc<McpGate>,
    voucher: Voucher,
}

impl McpEntryGate {
    #[must_use]
    pub fn new(gate: Arc<McpGate>, voucher: Voucher) -> Self {
        Self { gate, voucher }
    }
}

impl Entry for McpEntryGate {
    fn serve_mcp(&self, actor: &ActorName) -> Result<(), Failure> {
        if !self.gate.is_on() {
            return Err(Failure::new(RefusalCode::MCP_DISABLED, 1));
        }
        let actor = AiActor::new(actor.clone(), self.voucher.clone());
        serve_stdio(Arc::clone(&self.gate), actor)
    }
}
