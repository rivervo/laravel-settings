//! The package's settings: `config/settings.php`.

use laravel::config::Section;

/// The package's settings: `config/settings.php`.
#[derive(Debug, Clone, Section)]
pub struct SettingsConfig {
    /// The table of the database repository: `repositories.database.table`.
    #[section(default = "settings".to_owned())]
    pub table: String,

    /// Cache loaded settings: `cache.enabled`, `SETTINGS_CACHE_ENABLED`.
    #[env("SETTINGS_CACHE_ENABLED", default = false)]
    pub cache_enabled: bool,

    /// The cache store: `cache.store`. `None` uses the default store.
    pub cache_store: Option<String>,

    /// The prefix of the cache keys: `cache.prefix`.
    pub cache_prefix: Option<String>,

    /// How long cached settings live, in seconds: `cache.ttl`. `None` keeps them for a year.
    pub cache_ttl: Option<u64>,
}

/// The application's settings, or the defaults outside an application.
pub(crate) fn current() -> SettingsConfig {
    if laravel::context::Context::current().is_none() {
        return SettingsConfig::default();
    }

    laravel::config().get::<SettingsConfig>().cloned().unwrap_or_default()
}
