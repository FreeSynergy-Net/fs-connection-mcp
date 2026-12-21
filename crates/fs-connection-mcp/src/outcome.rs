//! Pattern: Value Object – arguments going in and the answer coming out; the answer knows which fields are secret.

use serde_json::{Map, Value};

use crate::command::ParamSpec;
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

    /// Splits the argument names by the command's DECLARED params: the declared names, and the COUNT of the others.
    /// An undeclared name is never kept as text (it could carry a value or a token).
    #[must_use]
    pub fn split_by(&self, declared: &[ParamSpec]) -> (Vec<ParamName>, u32) {
        let mut known = Vec::new();
        let mut unknown = 0u32;
        for key in self.0.keys() {
            match declared.iter().find(|p| p.name().as_str() == key) {
                Some(p) => known.push(p.name().clone()),
                None => unknown = unknown.saturating_add(1),
            }
        }
        (known, unknown)
    }

    /// For the door only.
    #[must_use]
    pub fn values(&self) -> &Map<String, Value> {
        &self.0
    }
}

/// How a field of an answer may be shown (no bare bool).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    Plain,
    Secret,
}

/// One field of an answer.
///
/// M1b: the real door adapter MUST mark every field of the basic type `secret` as [`Field::secret`]; the gate drops
/// such fields, so a field wrongly built as plain would be shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    name: FieldName,
    value: Value,
    sensitivity: Sensitivity,
}

impl Field {
    #[must_use]
    pub fn plain(name: FieldName, value: Value) -> Self {
        Self {
            name,
            value,
            sensitivity: Sensitivity::Plain,
        }
    }
    #[must_use]
    pub fn secret(name: FieldName, value: Value) -> Self {
        Self {
            name,
            value,
            sensitivity: Sensitivity::Secret,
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
    pub fn sensitivity(&self) -> Sensitivity {
        self.sensitivity
    }
    fn is_shown(&self) -> bool {
        self.sensitivity == Sensitivity::Plain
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
        let mut fields = self.0;
        fields.retain(Field::is_shown);
        Self(fields)
    }

    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.0
    }

    /// The answer as one JSON object (secret fields are not part of it, even if still held).
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        for f in self.0.iter().filter(|f| f.is_shown()) {
            map.insert(f.name.as_str().to_owned(), f.value.clone());
        }
        Value::Object(map)
    }
}
