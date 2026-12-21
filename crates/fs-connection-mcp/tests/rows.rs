//! Pattern: Conformance kit – the rows every MCP gate must pass (security rows of the order M1a, one test per row).

mod support;

use fs_connection_mcp::{Arguments, Effect, ParamName, RefusalCode, Verdict};
use support::{Mother, actor, args_with_secret_value, field, key};

#[test]
fn switch_off_serves_nothing_and_says_mcp_disabled() {
    let f = Mother {
        on: false,
        ..Mother::default()
    }
    .build();
    assert_eq!(
        f.gate.list_tools(&actor()).unwrap_err().code(),
        RefusalCode::MCP_DISABLED
    );
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::MCP_DISABLED);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn empty_allow_list_gives_an_empty_tool_list() {
    let f = Mother {
        allow: vec![],
        ..Mother::default()
    }
    .build();
    assert_eq!(f.gate.list_tools(&actor()).unwrap().len(), 0);
}

#[test]
fn allow_list_entry_is_listed_and_only_that() {
    let f = Mother::default().build();
    let names: Vec<_> = f
        .gate
        .list_tools(&actor())
        .unwrap()
        .iter()
        .map(|s| s.key().as_str().to_owned())
        .collect();
    assert_eq!(names, vec!["workflow.list"]);
}

#[test]
fn people_only_command_called_by_name_is_refused_and_door_not_reached() {
    // Even when the allow list names it: the audience filter wins.
    let f = Mother {
        allow: vec!["workflow.list", "person.list"],
        ..Mother::default()
    }
    .build();
    let listed = f.gate.list_tools(&actor()).unwrap();
    assert!(listed.iter().all(|s| s.key().as_str() != "person.list"));
    let r = f
        .gate
        .call_tool(&actor(), &key("person.list"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::PEOPLE_ONLY);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn write_command_is_refused_for_the_reader_profile() {
    let f = Mother {
        allow: vec!["workflow.list", "workflow.delete"],
        ..Mother::default()
    }
    .build();
    assert!(
        f.gate
            .list_tools(&actor())
            .unwrap()
            .iter()
            .all(|s| s.effect() == Effect::Read)
    );
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.delete"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::NOT_READ);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn not_listed_command_called_by_name_is_refused_here() {
    let f = Mother {
        allow: vec![],
        ..Mother::default()
    }
    .build();
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::NOT_ALLOWED);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn unknown_command_is_refused() {
    let f = Mother::default().build();
    let r = f
        .gate
        .call_tool(&actor(), &key("nothing.here"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::UNKNOWN_COMMAND);
}

#[test]
fn deny_listed_kind_is_never_listed_nor_callable_even_when_allowed() {
    let f = Mother {
        allow: vec!["workflow.list", "vault.read"],
        ..Mother::default()
    }
    .build();
    assert!(
        f.gate
            .list_tools(&actor())
            .unwrap()
            .iter()
            .all(|s| s.key().as_str() != "vault.read")
    );
    let r = f
        .gate
        .call_tool(&actor(), &key("vault.read"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::DENIED_KIND);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn the_log_row_names_actor_and_voucher_and_no_values() {
    let f = Mother::default().build();
    f.gate
        .call_tool(&actor(), &key("workflow.list"), &args_with_secret_value())
        .unwrap();
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.actor().as_str(), "claude-strategy");
    assert_eq!(row.voucher().as_str(), "kal");
    assert_eq!(row.command().as_str(), "workflow.list");
    assert_eq!(row.verdict(), &Verdict::Admitted);
    assert_eq!(
        row.argument_names()
            .iter()
            .map(ParamName::as_str)
            .collect::<Vec<_>>(),
        vec!["query"]
    );
    assert!(!format!("{row:?}").contains("TOPSECRET"));
}

#[test]
fn a_refused_call_is_logged_too() {
    let f = Mother {
        allow: vec![],
        ..Mother::default()
    }
    .build();
    let _ = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty());
    let rows = f.ledger.rows.lock().unwrap();
    assert_eq!(
        rows[0].verdict(),
        &Verdict::Refused(RefusalCode::NOT_ALLOWED)
    );
}

#[test]
fn refused_when_the_append_fails_and_door_not_reached() {
    let f = Mother {
        fail_ledger: true,
        ..Mother::default()
    }
    .build();
    let r = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .unwrap_err();
    assert_eq!(r.code(), RefusalCode::LEDGER_FAILED);
    assert_eq!(f.door.reached(), 0);
}

#[test]
fn a_secret_field_is_dropped() {
    let f = Mother {
        fields: vec![
            field("title", "visible", false),
            field("token", "hidden", true),
        ],
        ..Mother::default()
    }
    .build();
    let out = f
        .gate
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .unwrap();
    let names: Vec<_> = out
        .fields()
        .iter()
        .map(|x| x.name().as_str().to_owned())
        .collect();
    assert_eq!(names, vec!["title"]);
}
