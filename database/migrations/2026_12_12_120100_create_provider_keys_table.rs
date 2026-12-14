use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("provider_keys", |table| {
            table.id();
            table.string("provider").unique();
            table.text("key");
            table.timestamps();
        })
        .await
}
