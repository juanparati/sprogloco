use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("speech_settings", |table| {
            table.id();
            table.string("provider");
            table.string("model");
            table.string("voice");
            table.timestamps();
        })
        .await
}
