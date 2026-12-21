//! Pattern: Port + Value Object – where a read command is answered: the module that declared it and the key of the form of its kind
//! (`name@major.minor.0`). The port is [`Routes`]; [`RouteTable`] is the plain data value object that fills it until the catalog has a source
//! (card in `CHECKLIST.md`). A command without a route is never called (fail closed).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use crate::names::CommandKey;

/// The module and the form a read command is answered from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The module name (its socket is `default_socket(module)`).
    pub module: String,
    /// The form key as the contract writes it (`notes@1.0.0`).
    pub form: String,
}

/// Pattern: Port – the route of a command, if there is one.
pub trait Routes: Send + Sync {
    /// The route of `command`, if the source declared one.
    fn of(&self, command: &CommandKey) -> Option<Route>;
}

/// The routes as plain data, shared between whoever fills it and the seat link.
#[derive(Clone, Debug, Default)]
pub struct RouteTable(Arc<Mutex<BTreeMap<CommandKey, Route>>>);

impl RouteTable {
    /// An empty table (nothing is routed until a declaration says so).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Routes `command` to `route`.
    pub fn declare(&self, command: &CommandKey, route: Route) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(command.clone(), route);
    }
}

impl Routes for RouteTable {
    fn of(&self, command: &CommandKey) -> Option<Route> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(command)
            .cloned()
    }
}
