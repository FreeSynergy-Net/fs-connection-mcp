//! Pattern: Value Object (parse, don't validate) – the checked names of the bridge; a name exists only when it is well formed.

use std::fmt;

/// A name that was not well formed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameFault;

impl fmt::Display for NameFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("name-invalid")
    }
}
impl std::error::Error for NameFault {}

macro_rules! name_type {
    ($(#[$doc:meta])* $name:ident, $ok:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Reads the name from the outer edge (wire, file).
            ///
            /// # Errors
            /// [`NameFault`] when the text is empty or has a character the name does not allow.
            pub fn parse(text: &str) -> Result<Self, NameFault> {
                let ok: fn(char) -> bool = $ok;
                if text.is_empty() || text.len() > 128 || !text.chars().all(ok) {
                    return Err(NameFault);
                }
                Ok(Self(text.to_owned()))
            }

            /// The name as written (for the wire and the files).
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

name_type!(
    /// The name given with `--as`: lower-case words joined by `-` (never a person's display name).
    ActorName,
    |c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'
);
name_type!(
    /// A command key, `<kind>.<word>`.
    CommandKey,
    |c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.' || c == '_'
);
name_type!(
    /// The name of one parameter of a command.
    ParamName,
    |c| c.is_ascii_alphanumeric() || c == '-' || c == '_'
);
name_type!(
    /// The name of one field of an answer.
    FieldName,
    |c| c.is_ascii_alphanumeric() || c == '-' || c == '_'
);
name_type!(
    /// The kind of object a command works on (`workflow`, `vault`, ...).
    ObjectKind,
    |c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_'
);
name_type!(
    /// The NAME of a text object (`mcp.help.workflow-list`); the words live in the text module, never here.
    TextName,
    |c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.' || c == '_'
);
