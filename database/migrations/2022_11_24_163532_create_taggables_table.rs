use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("taggables", |table| {
            table.id();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.morphs("taggable");
            table.timestamps();
        })
        .await
}
