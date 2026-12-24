use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blog_posts", |table| {
            table.id();
            table.string("title");
            table.string("subtitle").nullable();
            table.text("description");
            table.string("feature_image").nullable();
            table.text("content_html").nullable();
            table.json("content_json").nullable();
            table.foreign_id("author_id").nullable().references("users").cascade_on_delete();
            table.integer("views").default(0);
            table.timestamps();
        })
        .await
}
