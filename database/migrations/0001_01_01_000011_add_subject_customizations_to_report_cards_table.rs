use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("report_cards", |table| {
            table.json("removed_subjects").default("[]");
            table.json("subject_names").default("{}");
        })
        .await
}
