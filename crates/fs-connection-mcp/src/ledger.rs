//! Pattern: Port (Hexagonal) with an append-only Journal – the ledger rows and the port that writes them.

use crate::actor::{AiActor, Voucher};
use crate::command::ParamSpec;
use crate::names::{ActorName, CommandKey, ParamName};
use crate::outcome::Arguments;
use crate::refusal::RefusalCode;

/// What happened to a call before the answer is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The filters let it pass; the door decides next.
    Admitted,
    /// Refused here, with the code.
    Refused(RefusalCode),
    /// FINAL row: the door answered and the answer was given.
    Done,
    /// FINAL row: the filters admitted, the door refused with this code.
    DoorRefused(RefusalCode),
}

/// One row: actor, voucher, command, verdict and the argument NAMES. It has no place for a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerRow {
    actor: ActorName,
    voucher: Voucher,
    command: CommandKey,
    verdict: Verdict,
    argument_names: Vec<ParamName>,
    unknown_arguments: u32,
    folded_attempts: u32,
}

impl LedgerRow {
    #[must_use]
    pub fn new(
        actor: &AiActor,
        command: &CommandKey,
        verdict: Verdict,
        arguments: &Arguments,
        declared: &[ParamSpec],
    ) -> Self {
        let (argument_names, unknown_arguments) = arguments.split_by(declared);
        Self {
            actor: actor.name().clone(),
            voucher: actor.voucher().clone(),
            command: command.clone(),
            verdict,
            argument_names,
            unknown_arguments,
            folded_attempts: 0,
        }
    }

    /// The same row, with the number of attempts that were counted and not written before it (the fold of a switched-off bridge).
    #[must_use]
    pub fn with_folded_attempts(self, folded_attempts: u32) -> Self {
        Self {
            folded_attempts,
            ..self
        }
    }

    /// How many attempts were folded into this row (a count, never a name).
    #[must_use]
    pub fn folded_attempts(&self) -> u32 {
        self.folded_attempts
    }

    /// The final row of the same call: same names and counts, the door's verdict.
    #[must_use]
    pub fn finished(&self, verdict: Verdict) -> Self {
        Self {
            verdict,
            ..self.clone()
        }
    }

    /// How many argument names were not declared (counted, never written as text).
    #[must_use]
    pub fn unknown_arguments(&self) -> u32 {
        self.unknown_arguments
    }
    #[must_use]
    pub fn actor(&self) -> &ActorName {
        &self.actor
    }
    #[must_use]
    pub fn voucher(&self) -> &Voucher {
        &self.voucher
    }
    #[must_use]
    pub fn command(&self) -> &CommandKey {
        &self.command
    }
    #[must_use]
    pub fn verdict(&self) -> &Verdict {
        &self.verdict
    }
    #[must_use]
    pub fn argument_names(&self) -> &[ParamName] {
        &self.argument_names
    }
}

/// The row could not be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LedgerFault(RefusalCode);

impl LedgerFault {
    #[must_use]
    pub fn new(code: RefusalCode) -> Self {
        Self(code)
    }
    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.0
    }
}

/// Pattern: Port + Journal – appends one row; the starter's ledger file stands behind it (M1b), fs-module-log later.
pub trait Ledger: Send + Sync {
    /// # Errors
    /// [`LedgerFault`] when the row was not written; the call is then refused.
    fn append(&self, row: &LedgerRow) -> Result<(), LedgerFault>;
}
