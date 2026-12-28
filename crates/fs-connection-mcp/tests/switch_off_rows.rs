//! Pattern: Conformance kit – M8: a call with the switch off is COUNTED by one ledger row of names, and a failing append never changes the answer.

mod support;

use fs_connection_mcp::{Arguments, RefusalCode, Verdict};
use support::{Mother, actor, args_with_secret_value, key};

#[test]
fn an_attempt_with_the_switch_off_is_counted_by_one_row_of_names() {
    let f = Mother {
        on: false,
        ..Mother::default()
    }
    .build();
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &args_with_secret_value())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::MCP_DISABLED);
    assert_eq!(f.door.reached(), 0);
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(rows.len(), 1, "one row per attempt, none for the list call");
    assert_eq!(
        rows[0].verdict(),
        &Verdict::Refused(RefusalCode::MCP_DISABLED)
    );
    assert_eq!(rows[0].command(), &key("workflow.list"));
    assert!(
        rows[0].argument_names().is_empty(),
        "no argument name is written while the bridge is off"
    );
    assert!(!format!("{:?}", rows[0]).contains("TOPSECRET-VALUE"));
}

#[test]
fn a_failing_append_never_changes_the_answer_of_a_switched_off_bridge() {
    let f = Mother {
        on: false,
        fail_ledger: true,
        ..Mother::default()
    }
    .build();
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::MCP_DISABLED);
    assert_eq!(f.door.reached(), 0);
}
