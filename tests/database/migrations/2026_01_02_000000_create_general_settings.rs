use laravel::db::AnyTransaction;
use laravel_settings::SettingsMigrator;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    SettingsMigrator.add("general.site_name", "Spatie").await?;
    SettingsMigrator.add("general.site_active", true).await?;
    SettingsMigrator.add_encrypted("general.api_key", "secret").await
}
