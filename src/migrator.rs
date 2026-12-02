//! `SettingsMigrator`: changes stored settings from migrations.

use serde::Serialize;
use serde_json::Value;

use crate::error::{InvalidSettingName, SettingAlreadyExists, SettingDoesNotExist};
use crate::repository;

fn parts(property: &str) -> laravel::Result<(&str, &str)> {
    match property.split('.').collect::<Vec<_>>().as_slice() {
        [group, name] => Ok((group, name)),
        _ => Err(InvalidSettingName(property.to_owned()).into()),
    }
}

fn json(value: impl Serialize) -> laravel::Result<Value> {
    serde_json::to_value(value).map_err(|error| laravel::Error::msg(error.to_string()))
}

/// Adds, renames, changes and deletes stored settings, usually from a migration: the PHP
/// package's `SettingsMigrator`, `$this->migrator` in a settings migration.
///
/// ```ignore
/// // database/migrations/2026_01_02_000000_create_general_settings.rs
/// use laravel_settings::SettingsMigrator;
///
/// pub async fn migrate(_tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
///     SettingsMigrator.add("general.site_name", "Spatie").await?;
///     SettingsMigrator.add("general.site_active", true).await
/// }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsMigrator;

impl SettingsMigrator {
    /// Adds a property `group.name` with a value: `add`.
    ///
    /// # Errors
    ///
    /// Fails with [`SettingAlreadyExists`] when it exists.
    pub async fn add(&self, property: &str, value: impl Serialize) -> laravel::Result<()> {
        let (group, name) = parts(property)?;
        if repository::property_exists(group, name).await? {
            return Err(
                SettingAlreadyExists(format!("Could not create setting {property} because it already exists")).into(),
            );
        }
        repository::create_property(group, name, &json(value)?, false).await
    }

    /// Adds an encrypted property: `addEncrypted`.
    ///
    /// # Errors
    ///
    /// As [`add`](Self::add).
    pub async fn add_encrypted(&self, property: &str, value: impl Serialize) -> laravel::Result<()> {
        let encrypted = laravel::crypt::encrypt(json(value)?)?;
        self.add(property, encrypted).await
    }

    /// Renames a property: `rename`.
    ///
    /// # Errors
    ///
    /// Fails when `from` doesn't exist or `to` does.
    pub async fn rename(&self, from: &str, to: &str) -> laravel::Result<()> {
        let (from_group, from_name) = parts(from)?;
        let (to_group, to_name) = parts(to)?;
        if !repository::property_exists(from_group, from_name).await? {
            return Err(SettingDoesNotExist(format!(
                "Could not rename setting {from} to {to} because it does not exist"
            ))
            .into());
        }
        if repository::property_exists(to_group, to_name).await? {
            return Err(SettingAlreadyExists(format!(
                "Could not rename setting {from} to {to} because it already exists"
            ))
            .into());
        }
        let payload = repository::property_payload(from_group, from_name).await?;
        let locked = repository::locked_properties(from_group)
            .await?
            .iter()
            .any(|name| name == from_name);
        repository::create_property(to_group, to_name, &payload, locked).await?;
        repository::delete_property(from_group, from_name).await
    }

    /// Changes a property's value with a closure: `update`.
    ///
    /// # Errors
    ///
    /// Fails with [`SettingDoesNotExist`] when it doesn't exist.
    pub async fn update(&self, property: &str, update: impl FnOnce(Value) -> Value) -> laravel::Result<()> {
        let (group, name) = parts(property)?;
        if !repository::property_exists(group, name).await? {
            return Err(
                SettingDoesNotExist(format!("Could not edit setting {property} because it does not exist")).into(),
            );
        }
        let payload = repository::property_payload(group, name).await?;
        let mut changed = serde_json::Map::new();
        changed.insert(name.to_owned(), update(payload));
        repository::update_properties_payload(group, &changed).await
    }

    /// Changes an encrypted property's value with a closure: `updateEncrypted`.
    ///
    /// # Errors
    ///
    /// As [`update`](Self::update).
    pub async fn update_encrypted(&self, property: &str, update: impl FnOnce(Value) -> Value) -> laravel::Result<()> {
        let mut failure = None;
        self.update(property, |payload| {
            let decrypted = payload
                .as_str()
                .and_then(|encrypted| laravel::crypt::decrypt::<Value>(encrypted).ok())
                .unwrap_or(payload);
            match laravel::crypt::encrypt(update(decrypted)) {
                Ok(encrypted) => Value::String(encrypted),
                Err(error) => {
                    failure = Some(error);
                    Value::Null
                }
            }
        })
        .await?;
        failure.map_or(Ok(()), Err)
    }

    /// Deletes a property: `delete`.
    ///
    /// # Errors
    ///
    /// Fails with [`SettingDoesNotExist`] when it doesn't exist.
    pub async fn delete(&self, property: &str) -> laravel::Result<()> {
        let (group, name) = parts(property)?;
        if !repository::property_exists(group, name).await? {
            return Err(
                SettingDoesNotExist(format!("Could not delete setting {property} because it does not exist")).into(),
            );
        }
        repository::delete_property(group, name).await
    }

    /// Deletes a property when it exists: `deleteIfExists`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn delete_if_exists(&self, property: &str) -> laravel::Result<()> {
        let (group, name) = parts(property)?;
        if repository::property_exists(group, name).await? {
            repository::delete_property(group, name).await?;
        }
        Ok(())
    }

    /// Whether a property exists: `exists`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn exists(&self, property: &str) -> laravel::Result<bool> {
        let (group, name) = parts(property)?;
        repository::property_exists(group, name).await
    }

    /// The migrator for one group, so properties are named without it: `inGroup`.
    #[must_use]
    pub fn in_group(&self, group: &str) -> SettingsBlueprint {
        SettingsBlueprint {
            group: group.to_owned(),
        }
    }
}

/// The properties of one group: PHP's `SettingsBlueprint`.
#[derive(Debug, Clone)]
pub struct SettingsBlueprint {
    group: String,
}

impl SettingsBlueprint {
    fn property(&self, name: &str) -> String {
        format!("{}.{name}", self.group)
    }

    /// `add`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::add`].
    pub async fn add(&self, name: &str, value: impl Serialize) -> laravel::Result<()> {
        SettingsMigrator.add(&self.property(name), value).await
    }

    /// `addEncrypted`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::add_encrypted`].
    pub async fn add_encrypted(&self, name: &str, value: impl Serialize) -> laravel::Result<()> {
        SettingsMigrator.add_encrypted(&self.property(name), value).await
    }

    /// `rename`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::rename`].
    pub async fn rename(&self, from: &str, to: &str) -> laravel::Result<()> {
        SettingsMigrator.rename(&self.property(from), &self.property(to)).await
    }

    /// `update`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::update`].
    pub async fn update(&self, name: &str, update: impl FnOnce(Value) -> Value) -> laravel::Result<()> {
        SettingsMigrator.update(&self.property(name), update).await
    }

    /// `delete`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::delete`].
    pub async fn delete(&self, name: &str) -> laravel::Result<()> {
        SettingsMigrator.delete(&self.property(name)).await
    }

    /// `deleteIfExists`.
    ///
    /// # Errors
    ///
    /// As [`SettingsMigrator::delete_if_exists`].
    pub async fn delete_if_exists(&self, name: &str) -> laravel::Result<()> {
        SettingsMigrator.delete_if_exists(&self.property(name)).await
    }
}
