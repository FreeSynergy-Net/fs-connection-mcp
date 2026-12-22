//! Pattern: Policy as Data – the allow list (`seat.ai.reader`) and the deny list of kinds, from the shipped data or handed in by the host (never from a path).

use serde::Deserialize;
use std::collections::BTreeSet;

use crate::names::{CommandKey, ObjectKind};

/// A data file could not be read or was not well formed. Never turned into an open list.
#[derive(Debug)]
pub struct ListFault(pub String);

impl std::fmt::Display for ListFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ListFault {}

#[derive(Deserialize)]
struct AllowFile {
    commands: Vec<String>,
}
#[derive(Deserialize)]
struct DenyFile {
    #[serde(default)]
    kinds: Vec<String>,
}

/// Data handed in by the HOST (the starter, from its own protected data). The only way to give the lists other data
/// than the shipped data; there is no constructor from a path, so a user-writable file cannot be named here.
#[derive(Clone, Debug)]
pub struct HostProvided(String);

impl HostProvided {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

/// Pattern: Policy as Data – the permit profile `seat.ai.reader`: the explicit allow list of read command keys.
#[derive(Clone, Debug, Default)]
pub struct Allowed(BTreeSet<CommandKey>);

impl Allowed {
    #[must_use]
    pub fn from_keys(keys: impl IntoIterator<Item = CommandKey>) -> Self {
        Self(keys.into_iter().collect())
    }

    /// # Errors
    /// [`ListFault`] when the text is not the allow-list shape.
    pub fn from_host(data: &HostProvided) -> Result<Self, ListFault> {
        Self::from_toml(&data.0)
    }

    fn from_toml(text: &str) -> Result<Self, ListFault> {
        let file: AllowFile = toml::from_str(text).map_err(|e| ListFault(e.to_string()))?;
        let keys = file
            .commands
            .iter()
            .map(|c| CommandKey::parse(c).map_err(|_| ListFault(format!("bad command key: {c}"))))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::from_keys(keys))
    }

    /// The list shipped with the crate (`workflow.list` only).
    ///
    /// # Errors
    /// [`ListFault`] only if the shipped file is damaged.
    pub fn shipped() -> Result<Self, ListFault> {
        Self::from_toml(include_str!("../data/allow-list.toml"))
    }

    #[must_use]
    pub fn lists(&self, key: &CommandKey) -> bool {
        self.0.contains(key)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Pattern: Policy as Data – the kinds that are never offered (vault, no-AI kinds).
#[derive(Clone, Debug)]
pub struct DenyKinds(BTreeSet<ObjectKind>);

/// The default is the floor alone (the vault), never an empty list.
impl Default for DenyKinds {
    fn default() -> Self {
        Self::from_kinds([])
    }
}

impl DenyKinds {
    #[must_use]
    pub fn from_kinds(kinds: impl IntoIterator<Item = ObjectKind>) -> Self {
        let mut all: BTreeSet<ObjectKind> = kinds.into_iter().collect();
        all.insert(Self::vault());
        Self(all)
    }

    /// # Errors
    /// [`ListFault`] when the text is not the deny-list shape.
    pub fn from_host(data: &HostProvided) -> Result<Self, ListFault> {
        Self::from_toml(&data.0)
    }

    fn from_toml(text: &str) -> Result<Self, ListFault> {
        let file: DenyFile = toml::from_str(text).map_err(|e| ListFault(e.to_string()))?;
        let kinds = file
            .kinds
            .iter()
            .map(|c| ObjectKind::parse(c).map_err(|_| ListFault(format!("bad kind: {c}"))))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::from_kinds(kinds))
    }

    /// The list shipped with the crate.
    ///
    /// # Errors
    /// [`ListFault`] only if the shipped file is damaged.
    pub fn shipped() -> Result<Self, ListFault> {
        Self::from_toml(include_str!("../data/deny-kinds.toml"))
    }

    /// The floor: the vault is denied in code, whatever any data says. Data can only add kinds.
    fn vault() -> ObjectKind {
        ObjectKind::parse("vault").unwrap_or_else(|_| unreachable!("a literal valid name"))
    }

    #[must_use]
    pub fn denies(&self, kind: &ObjectKind) -> bool {
        self.0.contains(kind)
    }

    /// Whether the kind with this name is denied.
    #[must_use]
    pub fn names(&self, kind: &str) -> bool {
        ObjectKind::parse(kind).is_ok_and(|k| self.denies(&k))
    }
}
