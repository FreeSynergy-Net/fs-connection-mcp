//! Pattern: Value Object – a declared command as the catalog states it.

use crate::names::{CommandKey, ObjectKind, ParamName, TextName};

/// Whether a command only reads or changes something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Read,
    Write,
}

/// Who may use a command at all (the declared flag `human_only`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    PeopleOnly,
}

/// The type of a parameter, from the declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Text,
    Number,
    Flag,
}

/// One declared parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSpec {
    name: ParamName,
    kind: ParamKind,
}

impl ParamSpec {
    #[must_use]
    pub fn new(name: ParamName, kind: ParamKind) -> Self {
        Self { name, kind }
    }
    #[must_use]
    pub fn name(&self) -> &ParamName {
        &self.name
    }
    #[must_use]
    pub fn kind(&self) -> ParamKind {
        self.kind
    }
}

/// One declared command of an installed module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    key: CommandKey,
    kind: ObjectKind,
    effect: Effect,
    audience: Audience,
    help: TextName,
    params: Vec<ParamSpec>,
}

impl CommandSpec {
    #[must_use]
    pub fn new(
        key: CommandKey,
        kind: ObjectKind,
        effect: Effect,
        audience: Audience,
        help: TextName,
    ) -> Self {
        Self {
            key,
            kind,
            effect,
            audience,
            help,
            params: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_param(mut self, param: ParamSpec) -> Self {
        self.params.push(param);
        self
    }

    #[must_use]
    pub fn key(&self) -> &CommandKey {
        &self.key
    }
    #[must_use]
    pub fn kind(&self) -> &ObjectKind {
        &self.kind
    }
    #[must_use]
    pub fn effect(&self) -> Effect {
        self.effect
    }
    #[must_use]
    pub fn audience(&self) -> Audience {
        self.audience
    }
    /// The NAME of the help text.
    #[must_use]
    pub fn help(&self) -> &TextName {
        &self.help
    }
    #[must_use]
    pub fn params(&self) -> &[ParamSpec] {
        &self.params
    }
}
