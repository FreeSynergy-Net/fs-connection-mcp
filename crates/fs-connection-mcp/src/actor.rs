//! Pattern: Value Object with a closed constructor – the only actor the entry knows is an AI actor.

use crate::names::{ActorName, NameFault};

/// The person who started the server: attribution only, never an actor and never a right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voucher(String);

impl Voucher {
    /// # Errors
    /// [`NameFault`] when the name is empty or has a control character.
    pub fn new(name: &str) -> Result<Self, NameFault> {
        if name.trim().is_empty() || name.chars().any(char::is_control) {
            return Err(NameFault);
        }
        Ok(Self(name.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An AI actor: the name given with `--as` plus the person who started the server as voucher.
///
/// It is the ONLY actor type of this crate: there is no person, owner or seat-of-a-person type and no conversion into this
/// one from anything else, so no `--as` value can produce one.
///
/// ```compile_fail
/// let _: fs_connection_mcp::AiActor = String::from("owner").into();
/// ```
///
/// ```compile_fail
/// let name = fs_connection_mcp::ActorName::parse("owner").unwrap();
/// let _ = fs_connection_mcp::AiActor::from(name);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiActor {
    name: ActorName,
    voucher: Voucher,
}

impl AiActor {
    #[must_use]
    pub fn new(name: ActorName, voucher: Voucher) -> Self {
        Self { name, voucher }
    }

    #[must_use]
    pub fn name(&self) -> &ActorName {
        &self.name
    }

    #[must_use]
    pub fn voucher(&self) -> &Voucher {
        &self.voucher
    }
}
