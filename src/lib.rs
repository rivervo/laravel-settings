//! Store strongly typed application settings: a port of
//! [spatie/laravel-settings](https://github.com/spatie/laravel-settings). See the
//! [README](https://github.com/rivervo/laravel-settings) for the guide.

mod config;
mod error;
pub mod events;
mod fields;
mod migrator;
mod provider;
mod repository;
mod settings;

pub use crate::config::SettingsConfig;
pub use crate::error::{InvalidSettingName, MissingSettings, SettingAlreadyExists, SettingDoesNotExist};
pub use crate::migrator::{SettingsBlueprint, SettingsMigrator};
pub use crate::provider::SettingsServiceProvider;
pub use crate::settings::Settings;
