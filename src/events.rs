//! The package's events.

use laravel::event::Event;
use serde_json::{Map, Value};

/// Settings are being saved: `SavingSettings`.
#[derive(Debug, Clone, Event)]
pub struct SavingSettings<S> {
    /// The settings being saved.
    pub settings: S,
    /// The values loaded before the change.
    pub original_values: Map<String, Value>,
}

/// Settings were saved: `SettingsSaved`.
#[derive(Debug, Clone, Event)]
pub struct SettingsSaved<S> {
    /// The saved settings.
    pub settings: S,
}

/// Settings were loaded: `SettingsLoaded`.
#[derive(Debug, Clone, Event)]
pub struct SettingsLoaded<S> {
    /// The loaded settings.
    pub settings: S,
    /// Whether they came from the cache.
    pub loaded_from_cache: bool,
}
