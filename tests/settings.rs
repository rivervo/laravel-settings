//! A port of the PHP package's `SettingsTest` and `SettingsMigratorTest`, where they map.

use laravel::testing::prelude::*;
use laravel_settings::{
    MissingSettings, SettingAlreadyExists, SettingDoesNotExist, Settings, SettingsConfig, SettingsMigrator,
    SettingsServiceProvider,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub site_name: String,
    pub site_active: bool,
    pub api_key: String,
    #[serde(default = "default_theme")]
    pub theme: String,
}

fn default_theme() -> String {
    "light".to_owned()
}

impl Settings for GeneralSettings {
    fn group() -> &'static str {
        "general"
    }

    fn encrypted() -> &'static [&'static str] {
        &["api_key"]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissingGroupSettings {
    pub name: String,
}

impl Settings for MissingGroupSettings {
    fn group() -> &'static str {
        "missing"
    }
}

/// SQLite in memory, or the database in `DATABASE_URL` (run the tests with `--features mysql` or
/// `--features postgres` for those drivers).
fn database_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".to_owned())
}

laravel::db::migrations!(fn migrations = "tests/database/migrations");

fn configure(config: impl Fn(&mut SettingsConfig) + Send + Sync + 'static) -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", database_url())])
        .with_envs([
            ("CACHE_STORE", "memory"),
            ("APP_KEY", "base64:2fl+Ktvkfl+Fuz4Qp/A75G2RTiWVA/ZoKZvp6fiiM10="),
        ])
        .with_providers(|providers| {
            providers.add(SettingsServiceProvider);
        })
        .with_config(move |settings, _| config(settings.section_mut::<SettingsConfig>()))
        .with_migrations(migrations())
        .refresh_database()
}

fn create() -> Application {
    configure(|_| {}).create()
}

#[laravel::test(app = create)]
async fn it_can_load_and_save_settings(_app: Application) -> laravel::Result<()> {
    assert_eq!(
        GeneralSettings::properties(),
        ["site_name", "site_active", "api_key", "theme"]
    );
    let mut settings = GeneralSettings::load().await?;
    assert_eq!(settings.site_name, "Spatie");
    assert!(settings.site_active);
    assert_eq!(settings.api_key, "secret");
    assert_eq!(settings.theme, "light");

    settings.site_name = "Rivervo".to_owned();
    settings.theme = "dark".to_owned();
    settings.save().await?;
    let reloaded = GeneralSettings::load().await?;
    assert_eq!(reloaded, settings);

    let stored: Option<serde_json::Value> = laravel::db::table("settings")
        .filter(laravel::db::col("name").eq("api_key"))
        .value("payload")
        .await?;
    let stored = stored.expect("the api_key payload");
    assert!(stored.is_string());
    assert!(!stored.to_string().contains("secret"));
    assert_eq!(settings.to_array()?["site_name"], json!("Rivervo"));
    Ok(())
}

#[laravel::test(app = create)]
async fn missing_settings_fail_to_load(_app: Application) -> laravel::Result<()> {
    let error = MissingGroupSettings::load().await.unwrap_err();
    let missing = error.downcast_ref::<MissingSettings>().expect("MissingSettings");
    assert_eq!(missing.missing, ["name"]);
    assert_eq!(missing.operation, "loading");
    Ok(())
}

#[laravel::test(app = create)]
async fn locked_properties_are_not_saved(_app: Application) -> laravel::Result<()> {
    GeneralSettings::lock(&["site_name"]).await?;
    assert!(GeneralSettings::is_locked("site_name").await?);
    let mut settings = GeneralSettings::load().await?;
    settings.site_name = "Changed".to_owned();
    settings.site_active = false;
    settings.save().await?;
    assert_eq!(settings.site_name, "Spatie");
    let reloaded = GeneralSettings::load().await?;
    assert_eq!(reloaded.site_name, "Spatie");
    assert!(!reloaded.site_active);

    GeneralSettings::unlock(&["site_name"]).await?;
    assert!(GeneralSettings::locked_properties().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn settings_can_be_faked_and_refreshed(_app: Application) -> laravel::Result<()> {
    let mut fake = GeneralSettings::load().await?;
    fake.site_name = "Faked".to_owned();
    fake.fake();
    assert_eq!(GeneralSettings::load().await?.site_name, "Faked");
    fake.refresh().await?;
    assert_eq!(fake.site_name, "Spatie");
    Ok(())
}

fn create_with_cache() -> Application {
    configure(|config| config.cache_enabled = true).create()
}

#[laravel::test(app = create_with_cache)]
async fn settings_are_cached(_app: Application) -> laravel::Result<()> {
    let mut settings = GeneralSettings::load().await?;
    laravel::db::table("settings")
        .filter(laravel::db::col("name").eq("site_name"))
        .update(laravel::db::Values::new().set("payload", laravel::db::Value::json("Direct")))
        .await?;
    assert_eq!(GeneralSettings::load().await?.site_name, "Spatie");
    settings.save().await?;
    assert_eq!(GeneralSettings::load().await?.site_name, "Spatie");
    assert_eq!(GeneralSettings::load().await?.api_key, "secret");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_migrator_changes_properties(_app: Application) -> laravel::Result<()> {
    let migrator = SettingsMigrator;
    assert!(migrator.exists("general.site_name").await?);
    assert!(
        migrator
            .add("general.site_name", "again")
            .await
            .unwrap_err()
            .is::<SettingAlreadyExists>()
    );

    migrator.rename("general.site_name", "general.name").await?;
    assert!(!migrator.exists("general.site_name").await?);
    migrator
        .update("general.name", |payload| {
            json!(format!("{} Updated", payload.as_str().unwrap()))
        })
        .await?;
    migrator
        .update_encrypted("general.api_key", |_| json!("new-secret"))
        .await?;
    migrator.rename("general.name", "general.site_name").await?;
    let settings = GeneralSettings::load().await?;
    assert_eq!(settings.site_name, "Spatie Updated");
    assert_eq!(settings.api_key, "new-secret");

    let group = migrator.in_group("blog");
    group.add("title", "Blog").await?;
    group.delete("title").await?;
    group.delete_if_exists("title").await?;
    assert!(
        migrator
            .delete("blog.title")
            .await
            .unwrap_err()
            .is::<SettingDoesNotExist>()
    );
    assert!(migrator.add("invalid", 1).await.is_err());
    Ok(())
}
