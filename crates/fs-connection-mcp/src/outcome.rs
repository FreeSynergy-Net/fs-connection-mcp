//! Pattern: Value Object – arguments going in and the answer coming out; the answer knows which fields are secret.

use serde_json::{Map, Value};

use crate::names::{FieldName, ParamName};

/// The arguments of a call. Values stay inside; the ledger can only ask for the NAMES.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arguments(Map<String, Value>);

impl Arguments {
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Reads the arguments from the wire object; names that are not well formed are dropped and reported by `None`.
    #[must_use]
    pub fn from_wire(map: Map<String, Value>) -> Option<Self> {
        map.keys()
            .all(|k| ParamName::parse(k).is_ok())
            .then_some(Self(map))
    }

    pub fn set(&mut self, name: &ParamName, value: Value) {
        self.0.insert(name.as_str().to_owned(), value);
    }

    /// The names only.
    #[must_use]
    pub fn names(&self) -> Vec<ParamName> {
        self.0
            .keys()
            .filter_map(|k| ParamName::parse(k).ok())
            .collect()
    }

    /// For the door only.
    #[must_use]
    pub fn values(&self) -> &Map<String, Value> {
        &self.0
    }
}

/// One field of an answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    name: FieldName,
    value: Value,
    secret: bool,
}

impl Field {
    #[must_use]
    pub fn plain(name: FieldName, value: Value) -> Self {
        Self {
            name,
            value,
            secret: false,
        }
    }
    #[must_use]
    pub fn secret(name: FieldName, value: Value) -> Self {
        Self {
            name,
            value,
            secret: true,
        }
    }
    #[must_use]
    pub fn name(&self) -> &FieldName {
        &self.name
    }
    #[must_use]
    pub fn value(&self) -> &Value {
        &self.value
    }
    #[must_use]
    pub fn is_secret(&self) -> bool {
        self.secret
    }
}

/// The answer of the door.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome(Vec<Field>);

impl Outcome {
    #[must_use]
    pub fn new(fields: Vec<Field>) -> Self {
        Self(fields)
    }

    /// The same answer without its secret fields (the floor: a secret is never shown).
    #[must_use]
    pub fn without_secrets(self) -> Self {
        Self(self.0.into_iter().filter(|f| !f.is_secret()).collect())
    }

    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.0
    }

    /// The answer as one JSON object (secret fields are not part of it, even if still held).
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        for f in self.0.iter().filter(|f| !f.is_secret()) {
            map.insert(f.name.as_str().to_owned(), f.value.clone());
        }
        Value::Object(map)
    }
}
