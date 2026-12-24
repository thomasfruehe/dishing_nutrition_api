use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("measurement_units", |table| {
            table.id();
            table.string("name");
            table.boolean("us_customary_unit");
            table.timestamps();
        })
        .await
}
