//! The service provider: `LaravelSettingsServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the [`SettingsConfig`](crate::SettingsConfig) section and the `settings` table's
/// migration:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_settings::SettingsServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsServiceProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for SettingsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}
