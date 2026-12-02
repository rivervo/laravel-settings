//! `Settings`: the PHP package's base class.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::config;
use crate::error::MissingSettings;
use crate::events::{SavingSettings, SettingsLoaded, SettingsSaved};
use crate::fields::field_names;
use crate::repository;

fn fake_key<S: 'static>() -> String {
    format!("laravel_settings.fake.{}", std::any::type_name::<S>())
}

fn to_map<S: Serialize>(settings: &S) -> laravel::Result<Map<String, Value>> {
    match serde_json::to_value(settings).map_err(|error| laravel::Error::msg(error.to_string()))? {
        Value::Object(map) => Ok(map),
        _ => Err(laravel::Error::msg("settings must serialize to a map")),
    }
}

fn from_map<S: DeserializeOwned>(map: Map<String, Value>) -> laravel::Result<S> {
    serde_json::from_value(Value::Object(map)).map_err(|error| laravel::Error::msg(error.to_string()))
}

fn encrypt(value: &Value) -> laravel::Result<Value> {
    Ok(Value::String(laravel::crypt::encrypt(value)?))
}

fn decrypt(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|encrypted| laravel::crypt::decrypt::<Value>(encrypted).ok())
        .unwrap_or_else(|| value.clone())
}

fn cache_key<S: Settings>() -> String {
    let config = config::current();
    format!(
        "{}{}",
        config
            .cache_prefix
            .map(|prefix| format!("{prefix}."))
            .unwrap_or_default(),
        S::cache_key()
    )
}

fn cache() -> Option<laravel::cache::Repository> {
    let config = config::current();
    if !config.cache_enabled {
        return None;
    }
    match &config.cache_store {
        Some(store) => laravel::cache::store(store).ok(),
        None => laravel::cache::manager().default_store().ok(),
    }
}

/// A group of settings stored in the `settings` table: the PHP package's `Settings` class. Each
/// field is one property; a field with `#[serde(default)]` falls back to its default when the
/// property isn't stored, as a PHP property with a default value does.
///
/// ```ignore
/// #[derive(Clone, Serialize, Deserialize)]
/// pub struct GeneralSettings {
///     pub site_name: String,
///     pub site_active: bool,
/// }
///
/// impl Settings for GeneralSettings {
///     fn group() -> &'static str {
///         "general"
///     }
/// }
///
/// let mut settings = GeneralSettings::load().await?;
/// settings.site_name = "Rivervo".to_owned();
/// settings.save().await?;
/// ```
pub trait Settings: Serialize + DeserializeOwned + Clone + Send + Sync + 'static {
    /// The settings' group: `group()`.
    fn group() -> &'static str;

    /// The properties stored encrypted: `encrypted()`.
    fn encrypted() -> &'static [&'static str] {
        &[]
    }

    /// The cache key: `cacheKey()`.
    fn cache_key() -> String {
        std::any::type_name::<Self>().to_owned()
    }

    /// The properties: the struct's fields.
    fn properties() -> &'static [&'static str] {
        field_names::<Self>()
    }

    /// Loads the settings: reading a PHP settings object.
    ///
    /// # Errors
    ///
    /// Fails with [`MissingSettings`] when a property without a default has no stored value, and
    /// when the query fails.
    fn load() -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            if laravel::context::Context::current().is_some()
                && let Some(fake) = laravel::context::get_hidden::<Value>(&fake_key::<Self>())
            {
                return serde_json::from_value(fake).map_err(|error| laravel::Error::msg(error.to_string()));
            }

            if let Some(cache) = cache()
                && let Ok(Some(cached)) = cache.get::<Map<String, Value>>(&cache_key::<Self>()).await
            {
                let mut values = cached;
                for name in Self::encrypted() {
                    if let Some(value) = values.get_mut(*name) {
                        *value = decrypt(value);
                    }
                }
                if let Ok(settings) = from_map::<Self>(values) {
                    laravel::event::dispatch(SettingsLoaded {
                        settings: settings.clone(),
                        loaded_from_cache: true,
                    })
                    .await?;
                    return Ok(settings);
                }
            }

            let settings = Self::load_from_repository().await?;
            if let Some(cache) = cache() {
                let mut values = to_map(&settings)?;
                for name in Self::encrypted() {
                    if let Some(value) = values.get_mut(*name) {
                        *value = encrypt(value)?;
                    }
                }
                let ttl = config::current().cache_ttl.unwrap_or(365 * 24 * 60 * 60);
                let ttl = laravel::time::SignedDuration::from_secs(i64::try_from(ttl).unwrap_or(i64::MAX));
                cache.put(&cache_key::<Self>(), values, ttl).await?;
            }
            laravel::event::dispatch(SettingsLoaded {
                settings: settings.clone(),
                loaded_from_cache: false,
            })
            .await?;
            Ok(settings)
        }
    }

    /// Loads the settings from the table, skipping the cache and fakes: `SettingsMapper::load`.
    ///
    /// # Errors
    ///
    /// As [`load`](Self::load).
    fn load_from_repository() -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            let mut values = repository::properties_in_group(Self::group()).await?;
            let properties = Self::properties();
            values.retain(|name, _| properties.contains(&name.as_str()));
            for name in Self::encrypted() {
                if let Some(value) = values.get_mut(*name) {
                    *value = decrypt(value);
                }
            }
            from_map::<Self>(values.clone()).map_err(|error| {
                let missing: Vec<String> = properties
                    .iter()
                    .filter(|name| !values.contains_key(**name))
                    .map(|name| (*name).to_owned())
                    .collect();
                if missing.is_empty() {
                    error
                } else {
                    MissingSettings {
                        class: std::any::type_name::<Self>(),
                        missing,
                        operation: "loading",
                    }
                    .into()
                }
            })
        }
    }

    /// Saves the settings, except locked properties, which are reloaded instead: `save()`.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn save(&mut self) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            let original = to_map(&Self::load_from_repository().await.ok().unwrap_or_else(|| self.clone()))?;
            laravel::event::dispatch(SavingSettings {
                settings: self.clone(),
                original_values: original,
            })
            .await?;

            let locked = repository::locked_properties(Self::group()).await?;
            let mut values = to_map(self)?;
            let mut changed = Map::new();
            for (name, value) in &values {
                if locked.contains(name) {
                    continue;
                }
                let payload = if Self::encrypted().contains(&name.as_str()) {
                    encrypt(value)?
                } else {
                    value.clone()
                };
                changed.insert(name.clone(), payload);
            }
            repository::update_properties_payload(Self::group(), &changed).await?;

            if !locked.is_empty() {
                let stored = repository::properties_in_group(Self::group()).await?;
                for name in &locked {
                    if let Some(value) = stored.get(name) {
                        let value = if Self::encrypted().contains(&name.as_str()) {
                            decrypt(value)
                        } else {
                            value.clone()
                        };
                        values.insert(name.clone(), value);
                    }
                }
                *self = from_map(values)?;
            }

            if let Some(cache) = cache() {
                cache.forget(&cache_key::<Self>()).await?;
            }
            laravel::event::dispatch(SettingsSaved { settings: self.clone() }).await?;
            Ok(())
        }
    }

    /// Reloads the settings: `refresh()`.
    ///
    /// # Errors
    ///
    /// As [`load`](Self::load).
    fn refresh(&mut self) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            *self = Self::load_from_repository().await?;
            Ok(())
        }
    }

    /// Locks properties, so saving doesn't change them: `lock()`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn lock(properties: &[&str]) -> impl Future<Output = laravel::Result<()>> + Send {
        let names: Vec<String> = properties.iter().map(|name| (*name).to_owned()).collect();
        async move { repository::set_locked(Self::group(), &names, true).await }
    }

    /// Unlocks properties: `unlock()`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn unlock(properties: &[&str]) -> impl Future<Output = laravel::Result<()>> + Send {
        let names: Vec<String> = properties.iter().map(|name| (*name).to_owned()).collect();
        async move { repository::set_locked(Self::group(), &names, false).await }
    }

    /// The locked properties: `getLockedProperties()`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn locked_properties() -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        repository::locked_properties(Self::group())
    }

    /// Whether a property is locked: `isLocked()`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn is_locked(property: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        let property = property.to_owned();
        async move { Ok(Self::locked_properties().await?.contains(&property)) }
    }

    /// The settings as a JSON map: `toArray()`.
    ///
    /// # Errors
    ///
    /// Fails when the settings can't be serialized.
    fn to_array(&self) -> laravel::Result<Map<String, Value>> {
        to_map(self)
    }

    /// Makes [`load`](Self::load) return these values for the rest of the current test,
    /// request or job: `fake()`.
    fn fake(&self) {
        if let Ok(value) = serde_json::to_value(self) {
            laravel::context::add_hidden(&fake_key::<Self>(), value);
        }
    }
}
