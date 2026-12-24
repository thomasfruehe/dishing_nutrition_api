use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("allergens_ingredients", |table| {
            table.id();
            table.foreign_id("allergen_id").constrained().cascade_on_delete();
            table.foreign_id("ingredient_id").constrained().cascade_on_delete();
            table.timestamps();
        })
        .await
}
