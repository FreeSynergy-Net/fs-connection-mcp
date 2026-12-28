//! Pattern: Counter with a window – the attempts of a switched-off bridge are folded into one counted ledger row per actor and command
//! per window, so a caller cannot grow the ledger by calling again and again; the table of keys is bounded, as a whole and per actor, and a
//! command that is not in the catalog is folded under ONE key per actor, so invented command names cannot fill it.
//!
//! A count is written with the NEXT row of its key (or of any key after a prune); a key that is never called again keeps its last
//! window's count in memory only, so the count of a row is "at least" what was folded before it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use crate::names::{ActorName, CommandKey};

/// One window of the fold: ten minutes.
pub const FOLD_WINDOW_MS: u64 = 600_000;
/// How many (actor, command) keys the fold holds at once; more are only counted (the overflow).
pub const FOLD_KEYS_MAX: usize = 1024;
/// How many keys one actor may hold at once; more of that actor are only counted, so one actor cannot fill the table for the others.
pub const FOLD_KEYS_PER_ACTOR: usize = 32;
/// The one key under which an actor's attempts at commands that are not in the catalog are folded.
const UNLISTED: &str = "*";

/// Pattern: Port – the milliseconds of a monotonic clock (the real one is `Instant`, a test steps its own).
pub trait FoldClock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// The real clock: milliseconds since the gate was made.
#[derive(Debug)]
pub struct MonotonicClock(Instant);

impl Default for MonotonicClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl FoldClock for MonotonicClock {
    fn now_ms(&self) -> u64 {
        u64::try_from(self.0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// What the gate does with one attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    /// Write a row. `folded` is how many attempts at THIS key were counted since its last row; `overflow` is how many attempts of other keys
    /// were only counted (no room, or a key that left the table): the row names them apart, never as its own.
    Write {
        /// Counted attempts of the key the row names.
        folded: u32,
        /// Counted attempts of keys the row does not name.
        overflow: u32,
    },
    /// Count it, write nothing.
    Folded,
}

#[derive(Clone, Copy)]
struct Slot {
    start: u64,
    folded: u32,
}

#[derive(Default)]
struct Table {
    slots: HashMap<(String, String), Slot>,
    /// Attempts of keys that did not fit or that left the table; the next written row carries them in its own field.
    overflow: u32,
}

/// The fold of the attempts with the switch off.
pub struct OffFold {
    clock: Arc<dyn FoldClock>,
    window_ms: u64,
    keys_max: usize,
    per_actor_max: usize,
    table: Mutex<Table>,
}

impl Default for OffFold {
    fn default() -> Self {
        Self::new(
            Arc::new(MonotonicClock::default()),
            FOLD_WINDOW_MS,
            FOLD_KEYS_MAX,
            FOLD_KEYS_PER_ACTOR,
        )
    }
}

impl OffFold {
    #[must_use]
    pub fn new(
        clock: Arc<dyn FoldClock>,
        window_ms: u64,
        keys_max: usize,
        per_actor_max: usize,
    ) -> Self {
        Self {
            clock,
            window_ms,
            keys_max,
            per_actor_max,
            table: Mutex::new(Table::default()),
        }
    }

    /// One attempt of `actor` at `command`; `listed` says whether the catalog has that command. An unlisted command is folded under one
    /// key per actor. The first attempt of a key in a window is written, the others are counted.
    #[must_use]
    pub fn admit(&self, actor: &ActorName, command: &CommandKey, listed: bool) -> Fold {
        let now = self.clock.now_ms();
        let name = if listed { command.as_str() } else { UNLISTED };
        let key = (actor.as_str().to_owned(), name.to_owned());
        let mut table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slot) = table.slots.get_mut(&key) {
            if now.saturating_sub(slot.start) < self.window_ms {
                slot.folded = slot.folded.saturating_add(1);
                return Fold::Folded;
            }
            let folded = slot.folded;
            *slot = Slot {
                start: now,
                folded: 0,
            };
            let overflow = std::mem::take(&mut table.overflow);
            return Fold::Write { folded, overflow };
        }
        let mine = |t: &Table| t.slots.keys().filter(|(a, _)| a == &key.0).count();
        if table.slots.len() >= self.keys_max || mine(&table) >= self.per_actor_max {
            // an expired slot leaves with its count moved to the overflow, so a count never vanishes while the process lives
            let window = self.window_ms;
            let mut moved = 0_u32;
            table.slots.retain(|_, s| {
                let live = now.saturating_sub(s.start) < window;
                if !live {
                    moved = moved.saturating_add(s.folded);
                }
                live
            });
            table.overflow = table.overflow.saturating_add(moved);
        }
        if table.slots.len() >= self.keys_max || mine(&table) >= self.per_actor_max {
            table.overflow = table.overflow.saturating_add(1);
            return Fold::Folded;
        }
        let overflow = std::mem::take(&mut table.overflow);
        table.slots.insert(
            key,
            Slot {
                start: now,
                folded: 0,
            },
        );
        Fold::Write {
            folded: 0,
            overflow,
        }
    }
}
