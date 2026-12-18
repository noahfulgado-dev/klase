use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("grades", |table| {
            table.id();
            table.foreign_id("student_id").constrained().cascade_on_delete();
            table.big_integer("quarter");
            table.big_integer("written_work").nullable();
            table.big_integer("performance_task").nullable();
            table.big_integer("quarterly_exam").nullable();
            table.timestamps();

            table.unique(["student_id", "quarter"]);
        })
        .await
}
