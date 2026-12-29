//! Pattern: Facade over the door – the gate filters (each filter only removes), writes the ledger row first, then tells the door.

use std::sync::{Arc, LazyLock};

use crate::actor::AiActor;
use crate::command::{Audience, CommandSpec, Effect};
use crate::ledger::{Ledger, LedgerRow, Verdict};
use crate::lists::{Allowed, DenyKinds};
use crate::names::CommandKey;
use crate::off_fold::{Fold, OffFold};
use crate::outcome::{Arguments, Outcome};
use crate::ports::{Catalog, Door, Switch};
use crate::refusal::{Refusal, RefusalCode};

/// The key under which a switched-off attempt at a command that is not in the catalog is written.
const UNLISTED_SHOWN: &str = "mcp.unlisted";

/// The fixed key, parsed ONCE. A row (`unlisted_key_parses`) proves it parses, so there is no fallback that could write the caller's text.
static UNLISTED_KEY: LazyLock<CommandKey> = LazyLock::new(|| {
    CommandKey::parse(UNLISTED_SHOWN).expect("the fixed key mcp.unlisted is a command key")
});

/// The bridge's core. It adds no rights of its own: the door is the wall, the filters only shape the list and refuse early.
pub struct McpGate {
    catalog: Arc<dyn Catalog>,
    door: Arc<dyn Door>,
    switch: Arc<dyn Switch>,
    allowed: Arc<Allowed>,
    deny: Arc<DenyKinds>,
    ledger: Arc<dyn Ledger>,
    off_fold: OffFold,
}

impl McpGate {
    #[must_use]
    pub fn new(
        catalog: Arc<dyn Catalog>,
        door: Arc<dyn Door>,
        switch: Arc<dyn Switch>,
        allowed: Arc<Allowed>,
        deny: Arc<DenyKinds>,
        ledger: Arc<dyn Ledger>,
    ) -> Self {
        Self {
            catalog,
            door,
            switch,
            allowed,
            deny,
            ledger,
            off_fold: OffFold::default(),
        }
    }

    /// The same gate with its own fold of the attempts of a switched-off bridge (another window, table size or clock).
    #[must_use]
    pub fn with_off_fold(mut self, off_fold: OffFold) -> Self {
        self.off_fold = off_fold;
        self
    }

    /// Whether the switch is on.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.switch.is_on()
    }

    /// The ONE filter chain, used by the list and by the call: kind deny list, audience, allow list, read only.
    fn admits(&self, spec: &CommandSpec) -> Result<(), RefusalCode> {
        if self.deny.denies(spec.kind()) {
            return Err(RefusalCode::DENIED_KIND);
        }
        if spec.audience() == Audience::PeopleOnly {
            return Err(RefusalCode::PEOPLE_ONLY);
        }
        if !self.allowed.lists(spec.key()) {
            return Err(RefusalCode::NOT_ALLOWED);
        }
        if spec.effect() != Effect::Read {
            return Err(RefusalCode::NOT_READ);
        }
        Ok(())
    }

    /// `tools/list`: the declared commands that pass every filter.
    ///
    /// # Errors
    /// `mcp-disabled` while the switch is off.
    pub fn list_tools(&self, _actor: &AiActor) -> Result<Vec<CommandSpec>, Refusal> {
        if !self.switch.is_on() {
            return Err(Refusal::new(RefusalCode::MCP_DISABLED));
        }
        Ok(self
            .catalog
            .commands()
            .into_iter()
            .filter(|s| self.admits(s).is_ok())
            .collect())
    }

    /// `tools/call`: the same filters again, the ledger row FIRST, then the door, then the final row; secret fields never come back.
    ///
    /// # Errors
    /// The code of the first filter that refuses, `ledger-failed` when the row cannot be written, or the door's refusal.
    pub fn call_tool(
        &self,
        actor: &AiActor,
        command: &CommandKey,
        arguments: &Arguments,
    ) -> Result<Outcome, Refusal> {
        if !self.switch.is_on() {
            // M8/M9: an attempt with the switch off is COUNTED: the first of an actor and command in a window is one row of names (actor,
            // voucher, command, the refusal, the attempts folded before it), no argument name and no value; the others only raise the
            // count, so a caller cannot grow the ledger. A row that cannot be written never changes the answer: it stays `mcp-disabled`,
            // and the door is not reached either way.
            let listed = self.catalog.commands().iter().any(|s| s.key() == command);
            if let Fold::Write { folded, overflow } =
                self.off_fold.admit(actor.name(), command, listed)
            {
                // a command the catalog does not have is written as the fixed key `mcp.unlisted`, never as the caller's own text
                let shown = if listed {
                    command.clone()
                } else {
                    UNLISTED_KEY.clone()
                };
                let row = LedgerRow::new(
                    actor,
                    &shown,
                    Verdict::Refused(RefusalCode::MCP_DISABLED),
                    arguments,
                    &[],
                )
                .with_folded_attempts(folded)
                .with_overflow(overflow, !listed);
                let _ = self.ledger.append(&row);
            }
            return Err(Refusal::new(RefusalCode::MCP_DISABLED));
        }
        let spec = self
            .catalog
            .commands()
            .into_iter()
            .find(|s| s.key() == command);
        let declared = spec.as_ref().map_or(&[][..], CommandSpec::params);
        let verdict = match &spec {
            None => Verdict::Refused(RefusalCode::UNKNOWN_COMMAND),
            Some(spec) => self
                .admits(spec)
                .and_then(|()| Self::declared_only(spec, arguments))
                .map_or_else(Verdict::Refused, |()| Verdict::Admitted),
        };
        let row = LedgerRow::new(actor, command, verdict, arguments, declared);
        if self.ledger.append(&row).is_err() {
            return Err(Refusal::new(RefusalCode::LEDGER_FAILED));
        }
        if let Verdict::Refused(code) = verdict {
            return Err(Refusal::new(code));
        }
        let answer = self.door.call(actor, command, arguments);
        let last = match &answer {
            Ok(_) => Verdict::Done,
            Err(refusal) => Verdict::DoorRefused(refusal.code()),
        };
        // The final row is written BEFORE the answer is given; if it cannot be, the answer is dropped.
        if self.ledger.append(&row.finished(last)).is_err() {
            return Err(Refusal::new(RefusalCode::LEDGER_FAILED));
        }
        answer.map(Outcome::without_secrets)
    }

    /// Every argument name must be declared by the command.
    fn declared_only(spec: &CommandSpec, arguments: &Arguments) -> Result<(), RefusalCode> {
        match arguments.split_by(spec.params()).1 {
            0 => Ok(()),
            _ => Err(RefusalCode::UNKNOWN_ARGUMENT),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{UNLISTED_KEY, UNLISTED_SHOWN};

    #[test]
    fn unlisted_key_parses() {
        assert_eq!(UNLISTED_KEY.as_str(), UNLISTED_SHOWN);
    }
}
