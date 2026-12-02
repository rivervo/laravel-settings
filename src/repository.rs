//! `DatabaseSettingsRepository`: settings stored in the `settings` table, one row per property.

use laravel::db::{self, Values, col};
use serde_json::{Map, Value};

use crate::config;

fn table() -> db::Builder {
    db::table(config::current().table)
}

fn decode(payload: &str) -> Value {
    serde_json::from_str(payload).unwrap_or(Value::Null)
}

fn encode(payload: &Value) -> String {
    serde_json::to_string(payload).unwrap_or_else(|_| "null".to_owned())
}

/// The properties of `group`, decoded: `getPropertiesInGroup`.
pub(crate) async fn properties_in_group(group: &str) -> laravel::Result<Map<String, Value>> {
    let rows: Vec<(String, String)> = table()
        .filter(col("group").eq(group.to_owned()))
        .select([col("name"), col("payload")])
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|(name, payload)| (name, decode(&payload)))
        .collect())
}

/// `checkIfPropertyExists`.
pub(crate) async fn property_exists(group: &str, name: &str) -> laravel::Result<bool> {
    table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("name").eq(name.to_owned()))
        .exists()
        .await
}

/// `getPropertyPayload`.
pub(crate) async fn property_payload(group: &str, name: &str) -> laravel::Result<Value> {
    let payload: Option<String> = table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("name").eq(name.to_owned()))
        .value("payload")
        .await?;
    Ok(payload.as_deref().map_or(Value::Null, decode))
}

/// `createProperty`.
pub(crate) async fn create_property(group: &str, name: &str, payload: &Value, locked: bool) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    table()
        .insert(
            Values::new()
                .set("group", group.to_owned())
                .set("name", name.to_owned())
                .set("payload", encode(payload))
                .set("locked", locked)
                .set("created_at", now)
                .set("updated_at", now),
        )
        .await?;
    Ok(())
}

/// `updatePropertiesPayload`: an upsert by group and name.
pub(crate) async fn update_properties_payload(group: &str, properties: &Map<String, Value>) -> laravel::Result<()> {
    if properties.is_empty() {
        return Ok(());
    }
    let now = laravel::now().timestamp();
    let rows: Vec<Values> = properties
        .iter()
        .map(|(name, payload)| {
            Values::new()
                .set("group", group.to_owned())
                .set("name", name.clone())
                .set("payload", encode(payload))
                .set("created_at", now)
                .set("updated_at", now)
        })
        .collect();
    table()
        .upsert(rows, ["group", "name"], ["payload", "updated_at"])
        .await?;
    Ok(())
}

/// `deleteProperty`.
pub(crate) async fn delete_property(group: &str, name: &str) -> laravel::Result<()> {
    table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("name").eq(name.to_owned()))
        .delete()
        .await?;
    Ok(())
}

/// `lockProperties` and `unlockProperties`.
pub(crate) async fn set_locked(group: &str, names: &[String], locked: bool) -> laravel::Result<()> {
    if names.is_empty() {
        return Ok(());
    }
    table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("name").is_in(names.to_vec()))
        .update(Values::new().set("locked", locked))
        .await?;
    Ok(())
}

/// `getLockedProperties`.
pub(crate) async fn locked_properties(group: &str) -> laravel::Result<Vec<String>> {
    table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("locked").eq(true))
        .pluck("name")
        .await
}
