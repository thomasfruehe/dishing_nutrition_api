use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("recipes", |table| {
            table.id();
            table.string("name");
            table.text("description");
            table.integer("time_estimate").default(0);
            table.integer("servings").default(2);
            table.string("feature_image").nullable();
            table.big_integer("video_id").nullable();
            table.timestamps();
        })
        .await
}
