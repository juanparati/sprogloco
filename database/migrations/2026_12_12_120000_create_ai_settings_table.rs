use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_settings", |table| {
            table.id();
            table.string("provider");
            table.string("model");
            table.timestamps();
        })
        .await
}
