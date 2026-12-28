//! Pattern: Conformance kit – M9: the attempts of a switched-off bridge are folded into one counted row per actor and command per window,
//! and the table of keys is bounded; a fold never changes the answer.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use fs_connection_mcp::{
    ActorName, AiActor, Allowed, Arguments, DenyKinds, FoldClock, McpGate, OffFold, RefusalCode,
    SwitchOff, Voucher,
};
use support::{FakeCatalog, FakeDoor, FakeLedger, key, stock};

const WINDOW: u64 = 1_000;

/// A clock the row steps by hand.
struct Steps(AtomicU64);
impl FoldClock for Steps {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct Off {
    gate: McpGate,
    door: Arc<FakeDoor>,
    ledger: Arc<FakeLedger>,
    clock: Arc<Steps>,
}

fn off(keys_max: usize, per_actor: usize) -> Off {
    let door = Arc::new(FakeDoor::default());
    let ledger = Arc::new(FakeLedger::default());
    let clock = Arc::new(Steps(AtomicU64::new(0)));
    let gate = McpGate::new(
        Arc::new(FakeCatalog(stock())),
        door.clone(),
        Arc::new(SwitchOff),
        Arc::new(Allowed::from_keys([key("workflow.list")])),
        Arc::new(DenyKinds::from_kinds([])),
        ledger.clone(),
    )
    .with_off_fold(OffFold::new(clock.clone(), WINDOW, keys_max, per_actor));
    Off {
        gate,
        door,
        ledger,
        clock,
    }
}

fn who(name: &str) -> AiActor {
    AiActor::new(
        ActorName::parse(name).unwrap(),
        Voucher::new("kal").unwrap(),
    )
}

fn call(f: &Off, actor: &AiActor, command: &str) {
    let r = f
        .gate
        .call_tool(actor, &key(command), &Arguments::empty())
        .unwrap_err();
    assert_eq!(
        r.code(),
        RefusalCode::MCP_DISABLED,
        "the answer never changes"
    );
}

#[test]
fn a_hundred_attempts_in_one_window_are_one_row() {
    let f = off(8, 8);
    let a = who("claude-strategy");
    for _ in 0..100 {
        call(&f, &a, "workflow.list");
    }
    assert_eq!(f.ledger.rows.lock().unwrap().len(), 1);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn another_actor_or_another_command_has_its_own_row() {
    let f = off(8, 8);
    let a = who("claude-strategy");
    call(&f, &a, "workflow.list");
    call(&f, &a, "workflow.delete");
    call(&f, &who("claude-worker"), "workflow.list");
    call(&f, &a, "workflow.list");
    assert_eq!(f.ledger.rows.lock().unwrap().len(), 3);
}

#[test]
fn the_row_of_the_next_window_says_how_many_attempts_were_folded() {
    let f = off(8, 8);
    let a = who("claude-strategy");
    for _ in 0..5 {
        call(&f, &a, "workflow.list");
    }
    f.clock.0.store(WINDOW, Ordering::SeqCst);
    call(&f, &a, "workflow.list");
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].folded_attempts(), 0);
    assert_eq!(
        rows[1].folded_attempts(),
        4,
        "four were counted after the first row"
    );
}

#[test]
fn an_attempt_just_inside_the_window_is_still_folded() {
    let f = off(8, 8);
    let a = who("claude-strategy");
    call(&f, &a, "workflow.list");
    f.clock.0.store(WINDOW - 1, Ordering::SeqCst);
    call(&f, &a, "workflow.list");
    assert_eq!(f.ledger.rows.lock().unwrap().len(), 1);
}

#[test]
fn keys_over_the_table_are_counted_and_the_next_row_carries_them() {
    let f = off(2, 8);
    let a = who("claude-strategy");
    call(&f, &a, "workflow.list");
    call(&f, &a, "workflow.delete");
    call(&f, &a, "vault.read");
    call(&f, &a, "person.list");
    assert_eq!(
        f.ledger.rows.lock().unwrap().len(),
        2,
        "the table holds two keys, the others are only counted"
    );
    f.clock.0.store(WINDOW, Ordering::SeqCst);
    call(&f, &a, "vault.read");
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(rows.len(), 3, "the stale keys left, the new key is written");
    assert_eq!(rows[2].overflow_attempts(), 2);
    assert_eq!(
        rows[2].folded_attempts(),
        0,
        "the overflow is its own field, never the count of the key the row names"
    );
}

#[test]
fn the_count_of_a_pruned_key_is_carried_to_the_next_row() {
    let f = off(2, 8);
    let a = who("claude-strategy");
    for _ in 0..4 {
        call(&f, &a, "workflow.list");
    }
    call(&f, &a, "workflow.delete");
    f.clock.0.store(WINDOW, Ordering::SeqCst);
    call(&f, &a, "vault.read");
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[2].overflow_attempts(),
        3,
        "the three counted attempts of the pruned key are not lost"
    );
    assert_eq!(rows[2].folded_attempts(), 0);
}

#[test]
fn a_failing_append_in_the_fold_never_changes_the_answer() {
    let f = off(8, 8);
    let failing = Arc::new(FakeLedger {
        fail: true,
        ..FakeLedger::default()
    });
    let gate = McpGate::new(
        Arc::new(FakeCatalog(stock())),
        f.door.clone(),
        Arc::new(SwitchOff),
        Arc::new(Allowed::from_keys([key("workflow.list")])),
        Arc::new(DenyKinds::from_kinds([])),
        failing,
    );
    let r = gate
        .call_tool(
            &who("claude-strategy"),
            &key("workflow.list"),
            &Arguments::empty(),
        )
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::MCP_DISABLED);
}

#[test]
fn one_actor_cannot_fill_the_table_for_the_others() {
    let f = off(8, 2);
    let a = who("claude-strategy");
    call(&f, &a, "workflow.list");
    call(&f, &a, "workflow.delete");
    call(&f, &a, "vault.read");
    call(&f, &who("claude-worker"), "workflow.list");
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(
        rows.len(),
        3,
        "two keys of the first actor, one of the second"
    );
    assert_eq!(rows[2].command(), &key("workflow.list"));
    assert_eq!(rows[2].actor().as_str(), "claude-worker");
    assert_eq!(
        rows[2].overflow_attempts(),
        1,
        "the one attempt of the first actor that had no room is counted apart"
    );
}

#[test]
fn commands_that_are_not_in_the_catalog_are_folded_under_one_key_per_actor() {
    let f = off(8, 8);
    let a = who("claude-strategy");
    for n in 0..20_u8 {
        call(&f, &a, &format!("invented.{}", char::from(b'a' + n)));
    }
    call(&f, &a, "workflow.list");
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(
        rows.len(),
        2,
        "one row for all invented names, one for the listed command"
    );
    assert!(rows[0].unlisted());
    assert_eq!(
        rows[0].command(),
        &key("mcp.unlisted"),
        "a caller's own command text never reaches the ledger"
    );
    assert!(!format!("{:?}", rows[0]).contains("invented"));
    assert!(!rows[1].unlisted());
}
