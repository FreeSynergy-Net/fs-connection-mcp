//! Pattern: Value Object – the names of the fields a module declared `secret`: the door adapter marks them [`Field::secret`] so the gate drops
//! them. One set per command, filled by whoever reads the declarations, read by the [`SeatDoor`](crate::SeatDoor).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use crate::names::{CommandKey, FieldName};

/// Which field names of which command are secret.
#[derive(Clone, Debug, Default)]
pub struct SecretNames(Arc<Mutex<BTreeMap<CommandKey, BTreeSet<FieldName>>>>);

impl SecretNames {
    /// An empty set (nothing is secret until a declaration says so).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares `field` of `command` as secret.
    pub fn declare(&self, command: &CommandKey, field: FieldName) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(command.clone())
            .or_default()
            .insert(field);
    }

    /// Whether `field` of the answer of `command` is secret.
    #[must_use]
    pub fn is_secret(&self, command: &CommandKey, field: &FieldName) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(command)
            .is_some_and(|set| set.contains(field))
    }
}
