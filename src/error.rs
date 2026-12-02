//! The package's errors.

/// Properties of a settings struct have no stored value: `MissingSettings`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Tried {operation} settings '{class}', and the following properties were missing: {}", .missing.join(", "))]
pub struct MissingSettings {
    /// The settings type.
    pub class: &'static str,
    /// The missing properties.
    pub missing: Vec<String>,
    /// `loading` or `saving`.
    pub operation: &'static str,
}

/// A migration added or renamed to a setting that exists: `SettingAlreadyExists`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SettingAlreadyExists(pub String);

/// A migration changed a setting that doesn't exist: `SettingDoesNotExist`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SettingDoesNotExist(pub String);

/// A setting name isn't `group.name`: `InvalidSettingName`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Setting {0} is not in the format group.name")]
pub struct InvalidSettingName(pub String);
