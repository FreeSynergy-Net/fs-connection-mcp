//! Pattern: Object Mother – ready-made fakes and sample objects for the kit rows (fake ports, one `Fixture` that wires a gate).
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use fs_connection_mcp::{
    ActorName, AiActor, Allowed, Arguments, Audience, Catalog, CommandKey, CommandSpec, DenyKinds,
    Door, Effect, Field, FieldName, Ledger, LedgerFault, LedgerRow, McpGate, ObjectKind, Outcome,
    ParamKind, ParamName, ParamSpec, Refusal, RefusalCode, Switch, TextName, Voucher,
};

pub fn key(s: &str) -> CommandKey {
    CommandKey::parse(s).unwrap()
}

pub fn actor() -> AiActor {
    AiActor::new(
        ActorName::parse("claude-strategy").unwrap(),
        Voucher::new("kal").unwrap(),
    )
}

pub fn spec(k: &str, kind: &str, effect: Effect, audience: Audience) -> CommandSpec {
    CommandSpec::new(
        key(k),
        ObjectKind::parse(kind).unwrap(),
        effect,
        audience,
        TextName::parse("mcp.help.sample").unwrap(),
    )
    .with_param(ParamSpec::new(
        ParamName::parse("query").unwrap(),
        ParamKind::Text,
    ))
}

/// The sample stock: a read command, a people-only read, a write, a vault read.
pub fn stock() -> Vec<CommandSpec> {
    vec![
        spec(
            "workflow.list",
            "workflow",
            Effect::Read,
            Audience::Everyone,
        ),
        spec("person.list", "person", Effect::Read, Audience::PeopleOnly),
        spec(
            "workflow.delete",
            "workflow",
            Effect::Write,
            Audience::Everyone,
        ),
        spec("vault.read", "vault", Effect::Read, Audience::Everyone),
    ]
}

pub struct FakeCatalog(pub Vec<CommandSpec>);
impl Catalog for FakeCatalog {
    fn commands(&self) -> Vec<CommandSpec> {
        self.0.clone()
    }
}

pub struct FakeSwitch(pub bool);
impl Switch for FakeSwitch {
    fn is_on(&self) -> bool {
        self.0
    }
}

#[derive(Default)]
pub struct FakeDoor {
    pub reached: Mutex<Vec<String>>,
    pub fields: Vec<Field>,
    pub refuse: Option<RefusalCode>,
}
impl Door for FakeDoor {
    fn call(
        &self,
        _actor: &AiActor,
        command: &CommandKey,
        _arguments: &Arguments,
    ) -> Result<Outcome, Refusal> {
        self.reached
            .lock()
            .unwrap()
            .push(command.as_str().to_owned());
        if let Some(code) = self.refuse {
            return Err(Refusal::new(code));
        }
        Ok(Outcome::new(self.fields.clone()))
    }
}
impl FakeDoor {
    pub fn reached(&self) -> usize {
        self.reached.lock().unwrap().len()
    }
}

#[derive(Default)]
pub struct FakeLedger {
    pub rows: Mutex<Vec<LedgerRow>>,
    pub fail: bool,
    /// Fails the append with this index (0 = first row, 1 = the final row).
    pub fail_at: Option<usize>,
}
impl Ledger for FakeLedger {
    fn append(&self, row: &LedgerRow) -> Result<(), LedgerFault> {
        if self.fail || self.fail_at == Some(self.rows.lock().unwrap().len()) {
            return Err(LedgerFault::new(RefusalCode::LEDGER_FAILED));
        }
        self.rows.lock().unwrap().push(row.clone());
        Ok(())
    }
}

pub struct Fixture {
    pub gate: McpGate,
    pub door: Arc<FakeDoor>,
    pub ledger: Arc<FakeLedger>,
}

pub struct Mother {
    pub on: bool,
    pub allow: Vec<&'static str>,
    pub fail_ledger: bool,
    pub fields: Vec<Field>,
    pub door_refuses: Option<RefusalCode>,
    pub fail_final_row: bool,
}
impl Default for Mother {
    fn default() -> Self {
        Self {
            on: true,
            allow: vec!["workflow.list"],
            fail_ledger: false,
            fields: vec![],
            door_refuses: None,
            fail_final_row: false,
        }
    }
}
impl Mother {
    pub fn build(self) -> Fixture {
        let door = Arc::new(FakeDoor {
            reached: Mutex::default(),
            fields: self.fields,
            refuse: self.door_refuses,
        });
        let ledger = Arc::new(FakeLedger {
            rows: Mutex::default(),
            fail: self.fail_ledger,
            fail_at: self.fail_final_row.then_some(1),
        });
        let allowed = Allowed::from_keys(self.allow.iter().map(|k| key(k)));
        let deny = DenyKinds::from_kinds([]);
        let gate = McpGate::new(
            Arc::new(FakeCatalog(stock())),
            door.clone(),
            Arc::new(FakeSwitch(self.on)),
            Arc::new(allowed),
            Arc::new(deny),
            ledger.clone(),
        );
        Fixture { gate, door, ledger }
    }
}

pub fn args_with_secret_value() -> Arguments {
    let mut a = Arguments::empty();
    a.set(
        &ParamName::parse("query").unwrap(),
        serde_json::json!("TOPSECRET-VALUE"),
    );
    a
}

pub fn field(name: &str, v: &str, secret: bool) -> Field {
    let n = FieldName::parse(name).unwrap();
    if secret {
        Field::secret(n, serde_json::json!(v))
    } else {
        Field::plain(n, serde_json::json!(v))
    }
}
