//! Pattern: Facade over the door + Adapter – the MCP bridge for module commands.
//!
//! The server knows only five ports ([`Catalog`], [`Door`], [`Switch`], [`Allowed`], [`Ledger`]) and one actor type
//! ([`AiActor`]). [`McpGate`] filters (each filter only removes), writes the ledger row first, then tells the door;
//! [`RmcpServer`] shows it over MCP with the official SDK `rmcp`. The door is the wall; this crate adds no rights.
//!
//! Honest limit: `--as <actor>` is self-declared; while the AI session runs as the person's operating system user this is
//! attribution and a well-behaved path, not a wall against the AI itself.

mod actor;
mod command;
mod entry;
mod gate;
mod ledger;
mod lists;
mod names;
mod off_fold;
mod outcome;
mod ports;
mod refusal;
mod routes;
mod seat_door;
mod secrets;
mod server;
mod socket_link;

pub use actor::{AiActor, Voucher};
pub use command::{Audience, CommandSpec, Effect, ParamKind, ParamSpec};
pub use entry::{Entry, Failure, McpEntryGate};
pub use gate::McpGate;
pub use ledger::{Ledger, LedgerFault, LedgerRow, Verdict};
pub use lists::{Allowed, DenyKinds, HostProvided, ListFault};
pub use names::{ActorName, CommandKey, FieldName, NameFault, ObjectKind, ParamName, TextName};
pub use off_fold::{
    FOLD_KEYS_MAX, FOLD_KEYS_PER_ACTOR, FOLD_WINDOW_MS, Fold, FoldClock, MonotonicClock, OffFold,
};
pub use outcome::{Arguments, Field, Outcome, Sensitivity};
pub use ports::{Catalog, Door, Switch, SwitchOff};
pub use refusal::{Refusal, RefusalCode};
pub use routes::{Route, RouteTable, Routes};
pub use seat_door::{LinkAnswer, LinkFault, NoSeatLink, SeatDoor, SeatLink};
pub use secrets::SecretNames;
pub use server::{RmcpServer, serve_stdio};
pub use socket_link::{SocketSeatLink, Sockets};
