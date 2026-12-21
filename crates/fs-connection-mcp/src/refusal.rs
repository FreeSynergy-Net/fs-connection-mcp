//! Pattern: Value Object – the protocol codes of a refusal and the refusal itself.

use std::fmt;

/// A protocol error code (the only bare words of the crate, §7a.10: fixed by the protocol of the door, not wording).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RefusalCode(&'static str);

impl RefusalCode {
    pub const MCP_DISABLED: Self = Self("mcp-disabled");
    pub const NOT_ALLOWED: Self = Self("not-allowed");
    pub const NOT_READ: Self = Self("not-read");
    pub const PEOPLE_ONLY: Self = Self("people-only");
    pub const DENIED_KIND: Self = Self("denied-kind");
    pub const UNKNOWN_COMMAND: Self = Self("unknown-command");
    pub const LEDGER_FAILED: Self = Self("ledger-failed");
    pub const UNKNOWN_ARGUMENT: Self = Self("unknown-argument");
    pub const BAD_ARGUMENTS: Self = Self("bad-arguments");
    pub const SERVE_FAILED: Self = Self("serve-failed");

    /// A code the door sent (the door owns its codes; this only carries them).
    #[must_use]
    pub const fn from_door(code: &'static str) -> Self {
        Self(code)
    }

    #[must_use]
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// A call that was not carried out, with its code. Shown as a tool error, never as a protocol error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(RefusalCode);

impl Refusal {
    #[must_use]
    pub fn new(code: RefusalCode) -> Self {
        Self(code)
    }

    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.0
    }
}
