use laravel::db::seeder;

/// The application has no seed data: the first account is created with `app:create-admin`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
