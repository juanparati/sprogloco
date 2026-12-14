use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("text_mistakes", |table| {
            table.id();
            table.foreign_id("text_id").constrained().cascade_on_delete();
            table.string("category");
            table.text("original");
            table.text("correction");
            table.text("explanation");
            table.string("fingerprint").length(40);
            table.timestamp("created_at");

            table.unique(["text_id", "fingerprint"]);
        })
        .await
}
