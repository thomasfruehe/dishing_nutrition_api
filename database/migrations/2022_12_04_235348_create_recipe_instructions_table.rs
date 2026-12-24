use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("recipe_instructions", |table| {
            table.id();
            table.text("instruction");
            table.foreign_id("recipe_id").constrained().cascade_on_delete();
            table.integer("order").default(1);
            table.timestamps();
        })
        .await
}
