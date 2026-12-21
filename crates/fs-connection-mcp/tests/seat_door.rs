//! Pattern: Test – the `SeatDoor` marks the fields a module declared `secret` (the gate drops them) and keeps `NoSeatLink` as the Null Object.

use std::sync::Arc;

use fs_connection_mcp::{
    ActorName, AiActor, Arguments, CommandKey, Door, FieldName, LinkAnswer, LinkFault, NoSeatLink,
    RefusalCode, SeatDoor, SeatLink, SecretNames, Sensitivity, Voucher,
};
use serde_json::json;

struct Gives;

impl SeatLink for Gives {
    fn call(&self, _: &AiActor, _: &CommandKey, _: &Arguments) -> Result<LinkAnswer, LinkFault> {
        Ok(LinkAnswer {
            fields: vec![("records".into(), json!([])), ("token".into(), json!("t"))],
        })
    }
}

struct GivesRows;

impl SeatLink for GivesRows {
    fn call(&self, _: &AiActor, _: &CommandKey, _: &Arguments) -> Result<LinkAnswer, LinkFault> {
        Ok(LinkAnswer {
            fields: vec![(
                "records".into(),
                json!([
                    {"id": "r1", "title": "t1", "token": "s1"},
                    {"id": "r2", "title": ["a"], "token": ["s2", "s3"], "deep": {"token": "s4", "ok": "k"}}
                ]),
            )],
        })
    }
}

fn actor() -> AiActor {
    AiActor::new(
        ActorName::parse("claude-test").expect("name"),
        Voucher::new("tester").expect("voucher"),
    )
}

#[test]
fn a_declared_secret_field_is_marked_and_dropped() {
    let key = CommandKey::parse("shelf.list").expect("key");
    let secrets = SecretNames::new();
    secrets.declare(&key, FieldName::parse("token").expect("field"));
    let door = SeatDoor::new(Arc::new(Gives), secrets);
    let answer = door
        .call(&actor(), &key, &Arguments::empty())
        .expect("answered");
    let sens: Vec<_> = answer
        .fields()
        .iter()
        .map(fs_connection_mcp::Field::sensitivity)
        .collect();
    assert_eq!(sens, [Sensitivity::Plain, Sensitivity::Secret]);
    assert!(
        answer
            .clone()
            .without_secrets()
            .to_json()
            .get("token")
            .is_none()
    );
}

#[test]
fn no_seat_link_refuses_every_call() {
    let door = SeatDoor::new(Arc::new(NoSeatLink), SecretNames::new());
    let key = CommandKey::parse("shelf.list").expect("key");
    let refused = door
        .call(&actor(), &key, &Arguments::empty())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::from_door("no-seat"));
}

#[test]
fn a_secret_inside_the_rows_of_a_page_is_struck_by_the_second_wall() {
    let key = CommandKey::parse("shelf.list").expect("key");
    let secrets = SecretNames::new();
    secrets.declare(&key, FieldName::parse("token").expect("field"));
    let door = SeatDoor::new(Arc::new(GivesRows), secrets);
    let shown = door
        .call(&actor(), &key, &Arguments::empty())
        .expect("answered")
        .without_secrets()
        .to_json();
    assert_eq!(
        shown["records"],
        json!([
            {"id": "r1", "title": "t1"},
            {"id": "r2", "title": ["a"], "deep": {"ok": "k"}}
        ])
    );
}
