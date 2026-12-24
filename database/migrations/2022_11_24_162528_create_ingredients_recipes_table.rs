use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ingredients_recipes", |table| {
            table.id();
            table.foreign_id("recipe_id").constrained().cascade_on_delete();
            table.foreign_id("ingredient_id").constrained().cascade_on_delete();
            table.big_integer("measurement_unit_id");
            table.integer("order");
            table.string("quantity");
            table.timestamps();
        })
        .await
}
