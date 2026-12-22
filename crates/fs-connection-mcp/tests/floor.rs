//! Pattern: Conformance kit – the floor: the entry knows only AI actors, and its data files fail closed.

use fs_connection_mcp::{ActorName, AiActor, Allowed, DenyKinds, HostProvided, Voucher};

#[test]
fn shipped_allow_list_offers_workflow_list_and_nothing_dangerous() {
    let shipped = Allowed::shipped().unwrap();
    let key = |k: &str| fs_connection_mcp::CommandKey::parse(k).unwrap();
    assert!(shipped.lists(&key("workflow.list")));
    for never in ["form.read", "workflow.run", "vault.lease"] {
        assert!(!shipped.lists(&key(never)), "{never} must not be shipped");
    }
}

/// Allow-only: the shipped file holds exactly the reviewed set, so a new word is a reviewed change.
#[test]
fn shipped_allow_list_is_exactly_the_reviewed_set() {
    const REVIEWED: [&str; 1] = ["workflow.list"];
    let text = include_str!("../data/allow-list.toml");
    let file: toml::Table = toml::from_str(text).unwrap();
    let words: Vec<&str> = file["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    assert_eq!(words, REVIEWED);
}

#[test]
fn shipped_deny_list_names_the_vault() {
    assert!(DenyKinds::shipped().unwrap().names("vault"));
}

#[test]
fn a_broken_allow_file_is_an_error_not_an_open_list() {
    assert!(Allowed::from_host(&HostProvided::new("commands = 5")).is_err());
    assert!(Allowed::from_host(&HostProvided::new("")).is_err());
}

#[test]
fn an_actor_name_is_checked_when_it_is_made() {
    assert!(ActorName::parse("").is_err());
    assert!(ActorName::parse("Owner Kal").is_err());
    assert!(ActorName::parse("claude-strategy").is_ok());
}

#[test]
fn an_ai_actor_is_made_only_from_an_actor_name_and_a_voucher() {
    let a = AiActor::new(
        ActorName::parse("claude-a").unwrap(),
        Voucher::new("kal").unwrap(),
    );
    assert_eq!(a.name().as_str(), "claude-a");
    assert_eq!(a.voucher().as_str(), "kal");
}

#[test]
fn the_vault_is_denied_whatever_the_data_says() {
    for text in ["kinds = []", "", "kinds = [\"person\"]"] {
        let d = DenyKinds::from_host(&HostProvided::new(text)).unwrap();
        assert!(d.names("vault"), "text: {text:?}");
    }
    assert!(DenyKinds::from_kinds([]).names("vault"));
}

#[test]
fn the_data_can_only_add_kinds() {
    let d = DenyKinds::from_host(&HostProvided::new("kinds = [\"person\"]")).unwrap();
    assert!(d.names("person") && d.names("vault"));
}

#[test]
fn the_default_deny_list_is_the_floor_not_empty() {
    use fs_connection_mcp::DenyKinds;
    assert!(DenyKinds::default().names("vault"));
}
