# Settings for Laravel Rust

`laravel-settings` is a port of [spatie/laravel-settings](https://github.com/spatie/laravel-settings) to [Laravel Rust](https://crates.io/crates/laravel-rust). It stores strongly typed application settings in the database: each settings struct is a group, and each field a property.

> [!NOTE]
> This is a community port maintained by [Rivervo](https://github.com/rivervo). It is not an official Spatie package. It follows spatie/laravel-settings **3.10.3**: the same `settings` table (one row per property, the payload as JSON), groups, locking, encrypted properties, cache, events and settings migrator, with Rust naming. All credit for the design goes to [Spatie](https://spatie.be) and the package's contributors.

- [Installation](#installation)
- [Defining settings](#defining-settings)
- [Using settings](#using-settings)
- [Migrations](#migrations)
- [Locking properties](#locking-properties)
- [Encrypted properties](#encrypted-properties)
- [Caching](#caching)
- [Faking settings in tests](#faking-settings-in-tests)
- [Events](#events)
- [Testing](#testing)
- [Differences from PHP](#differences-from-php)
- [Not yet ported (planned for a later release)](#not-yet-ported-planned-for-a-later-release)
- [License](#license)

## Installation

```shell
cargo add laravel-settings
```

Register the service provider in `src/app.rs`. It adds the migration of the `settings` table:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_settings::SettingsServiceProvider);
    })
```

## Defining settings

A settings struct derives `Serialize` and `Deserialize` and names its group:

```rust
use laravel_settings::Settings;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub site_name: String,
    pub site_active: bool,
    #[serde(default)]
    pub theme: Option<String>,
}

impl Settings for GeneralSettings {
    fn group() -> &'static str {
        "general"
    }
}
```

Each field is a property, stored as JSON, so any serde type works: numbers, strings, enums, lists, structs and dates. A field with `#[serde(default)]` uses its default when the property isn't stored, as a PHP property with a default value does.

## Using settings

```rust
pub async fn index() -> laravel::Result<View> {
    let settings = GeneralSettings::load().await?;
    Ok(view("index", data! { site_name: settings.site_name }))
}

pub async fn update(Valid(input): Valid<GeneralSettingsForm>) -> laravel::Result<Redirect> {
    let mut settings = GeneralSettings::load().await?;
    settings.site_name = input.site_name;
    settings.site_active = input.site_active;
    settings.save().await?;
    Ok(Redirect::back())
}
```

Loading fails with `MissingSettings` when a property without a default isn't stored. `refresh()` reloads the values, and `to_array()` returns them as a JSON map.

## Migrations

Properties are created by migrations with `SettingsMigrator`, PHP's `$this->migrator`:

```rust
// database/migrations/2026_01_02_000000_create_general_settings.rs
use laravel::db::AnyTransaction;
use laravel_settings::SettingsMigrator;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    SettingsMigrator.add("general.site_name", "Spatie").await?;
    SettingsMigrator.add("general.site_active", true).await
}
```

The migrator also has `add_encrypted`, `rename`, `update` (with a closure of the value), `update_encrypted`, `delete`, `delete_if_exists` and `exists`, and `in_group("general")` for a group's properties without the prefix.

## Locking properties

Locked properties keep their stored value when the settings are saved:

```rust
GeneralSettings::lock(&["site_name"]).await?;
GeneralSettings::unlock(&["site_name"]).await?;
GeneralSettings::is_locked("site_name").await?;
GeneralSettings::locked_properties().await?;
```

## Encrypted properties

```rust
impl Settings for GeneralSettings {
    fn group() -> &'static str { "general" }

    fn encrypted() -> &'static [&'static str] {
        &["api_key"]
    }
}
```

They're encrypted with the application key when saved, and decrypted when loaded.

## Caching

Set `SETTINGS_CACHE_ENABLED=true`, or the `SettingsConfig` fields `cache_enabled`, `cache_store`, `cache_prefix` and `cache_ttl` (PHP's `cache.*`). Saving clears the cached settings.

## Faking settings in tests

```rust
let mut settings = GeneralSettings::load().await?;
settings.site_name = "Faked".to_owned();
settings.fake();

GeneralSettings::load().await?; // returns the fake for the rest of the test
```

## Events

`laravel_settings::events` has `SavingSettings<S>`, `SettingsSaved<S>` and `SettingsLoaded<S>`.

## Testing

```shell
cargo test --all-features
```

## Differences from PHP

- Settings are loaded with `S::load().await` instead of being injected; `fake()` applies to the current test, request or job.
- Properties are the struct's fields, read from its `Deserialize` implementation, and serde does the casting that PHP's settings casts do.
- Encrypted values use Laravel Rust's encryption, so they can't be shared with a PHP application.
- Locking is a set of associated functions rather than methods on a loaded instance.

## Not yet ported (planned for a later release)

- The Redis repository and several repositories (`repository()`).
- Settings discovery and the `settings:discover`, `settings:clear-discovered`, `settings:clear-cache` and `make:setting` / `make:settings-migration` commands.
- The `LoadingSettings` event and casts for properties that serde can't handle.

## License

MIT. See [LICENSE.md](LICENSE.md).
