use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("health_history").await? {
        return Ok(());
    }
    tx.schema()
        .create("health_history", |table| {
            table.id();
            table.big_integer("finished_at").index();
            table.text("snapshot");
        })
        .await
}
