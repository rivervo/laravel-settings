use laravel::db::Transaction;
use laravel_settings::SettingsMigrator;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    SettingsMigrator.add("general.site_name", "Spatie").await?;
    SettingsMigrator.add("general.site_active", true).await?;
    SettingsMigrator.add_encrypted("general.api_key", "secret").await
}
