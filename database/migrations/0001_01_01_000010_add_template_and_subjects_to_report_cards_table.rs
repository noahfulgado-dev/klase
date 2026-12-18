use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("report_cards", |table| {
            table.string("template").default("deped");
            table.json("subjects").default("[]");
        })
        .await
}
