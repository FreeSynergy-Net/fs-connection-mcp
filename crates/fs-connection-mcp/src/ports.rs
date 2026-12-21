//! Pattern: Port (Hexagonal) – what the server knows of the outside: the catalog, the door and the switch.

use crate::actor::AiActor;
use crate::command::CommandSpec;
use crate::names::CommandKey;
use crate::outcome::{Arguments, Outcome};
use crate::refusal::Refusal;

/// Pattern: Port + Registry reader – the declared commands of the installed modules.
pub trait Catalog: Send + Sync {
    fn commands(&self) -> Vec<CommandSpec>;
}

/// Pattern: Port + Facade – the door. The real one (M1b) is `connect_seat` plus `invokeIf`; the door is the wall and checks again.
pub trait Door: Send + Sync {
    /// # Errors
    /// The door's [`Refusal`] with its code.
    fn call(
        &self,
        actor: &AiActor,
        command: &CommandKey,
        arguments: &Arguments,
    ) -> Result<Outcome, Refusal>;
}

/// Pattern: Port + Null Object (off) – the human-only setting `fs.mcp.enabled`; the default is NO.
pub trait Switch: Send + Sync {
    fn is_on(&self) -> bool;
}

/// The default switch: off.
#[derive(Clone, Copy, Debug, Default)]
pub struct SwitchOff;

impl Switch for SwitchOff {
    fn is_on(&self) -> bool {
        false
    }
}
