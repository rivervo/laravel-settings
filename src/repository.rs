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

/// Binds a payload as JSON, which the `json` column takes on every driver (PostgreSQL refuses text
/// there), and SQLite stores as text.
fn encode(payload: &Value) -> db::Value<'static> {
    db::Value::json(payload)
}

/// A `payload` column, decoded. SQLite (and a text column) reads it as text, while MySQL's and
/// PostgreSQL's `json` columns read only as JSON.
struct Payload(Value);

impl db::Decode for Payload {
    fn decode(row: &db::AnyRow, index: usize) -> laravel::Result<Self> {
        match <String as db::Decode>::decode(row, index) {
            Ok(text) => Ok(Self(decode(&text))),
            Err(_) => <Value as db::Decode>::decode(row, index).map(Self),
        }
    }
}

/// The properties of `group`, decoded: `getPropertiesInGroup`.
pub(crate) async fn properties_in_group(group: &str) -> laravel::Result<Map<String, Value>> {
    let rows: Vec<(String, Payload)> = table()
        .filter(col("group").eq(group.to_owned()))
        .select([col("name"), col("payload")])
        .get()
        .await?;
    Ok(rows.into_iter().map(|(name, payload)| (name, payload.0)).collect())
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
    let payload: Option<Payload> = table()
        .filter(col("group").eq(group.to_owned()))
        .filter(col("name").eq(name.to_owned()))
        .value("payload")
        .await?;
    Ok(payload.map_or(Value::Null, |payload| payload.0))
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
