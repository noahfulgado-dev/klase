use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("classrooms", |table| {
            table.integer("written_work_weight").default(30);
            table.integer("performance_task_weight").default(50);
            table.integer("quarterly_exam_weight").default(20);
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.drop_column([
                "written_work_weight",
                "performance_task_weight",
                "quarterly_exam_weight",
            ]);
        })
        .await
}
