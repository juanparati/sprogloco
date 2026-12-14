use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("text_lookups", |table| {
            table.id();
            table.foreign_id("text_id").constrained().cascade_on_delete();
            table.text("phrase");
            table.text("danish");
            table.string("dictionary_form");
            table.string("fingerprint").length(40);
            table.timestamp("created_at");

            table.unique(["text_id", "fingerprint"]);
        })
        .await
}
