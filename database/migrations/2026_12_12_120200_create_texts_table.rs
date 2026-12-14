use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("texts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title").nullable();
            table.string("helper_language").length(4);
            table.text("body");
            table.json("result");
            table.timestamps();

            table.index(["user_id", "updated_at"]);
        })
        .await
}
