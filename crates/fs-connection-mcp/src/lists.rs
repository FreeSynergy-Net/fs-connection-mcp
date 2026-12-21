//! Pattern: Policy as Data – the allow list (`seat.ai.reader`) and the deny list of kinds, read from files at start.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Deserialize;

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
    kinds: Vec<String>,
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
    pub fn from_toml(text: &str) -> Result<Self, ListFault> {
        let file: AllowFile = toml::from_str(text).map_err(|e| ListFault(e.to_string()))?;
        let keys = file
            .commands
            .iter()
            .map(|c| CommandKey::parse(c).map_err(|_| ListFault(format!("bad command key: {c}"))))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::from_keys(keys))
    }

    /// # Errors
    /// [`ListFault`] when the file is missing or not well formed.
    pub fn read(path: &Path) -> Result<Self, ListFault> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| ListFault(format!("{}: {e}", path.display())))?;
        Self::from_toml(&text)
    }

    /// The list shipped with the crate (empty).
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
#[derive(Clone, Debug, Default)]
pub struct DenyKinds(BTreeSet<ObjectKind>);

impl DenyKinds {
    #[must_use]
    pub fn from_kinds(kinds: impl IntoIterator<Item = ObjectKind>) -> Self {
        Self(kinds.into_iter().collect())
    }

    /// # Errors
    /// [`ListFault`] when the text is not the deny-list shape.
    pub fn from_toml(text: &str) -> Result<Self, ListFault> {
        let file: DenyFile = toml::from_str(text).map_err(|e| ListFault(e.to_string()))?;
        let kinds = file
            .kinds
            .iter()
            .map(|c| ObjectKind::parse(c).map_err(|_| ListFault(format!("bad kind: {c}"))))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::from_kinds(kinds))
    }

    /// # Errors
    /// [`ListFault`] when the file is missing or not well formed.
    pub fn read(path: &Path) -> Result<Self, ListFault> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| ListFault(format!("{}: {e}", path.display())))?;
        Self::from_toml(&text)
    }

    /// The list shipped with the crate.
    ///
    /// # Errors
    /// [`ListFault`] only if the shipped file is damaged.
    pub fn shipped() -> Result<Self, ListFault> {
        Self::from_toml(include_str!("../data/deny-kinds.toml"))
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
