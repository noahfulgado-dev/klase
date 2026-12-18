use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("report_cards", |table| {
            table.id();
            table.foreign_id("student_id").constrained().cascade_on_delete();
            table.string("lrn").nullable();
            table.integer("age").nullable();
            table.string("sex").nullable();
            table.string("grade_level").nullable();
            table.string("track").nullable();
            table.string("region").nullable();
            table.string("division").nullable();
            table.string("district").nullable();
            table.string("municipality").nullable();
            table.string("school_name").nullable();
            table.text("term_1_remarks").nullable();
            table.text("term_2_remarks").nullable();
            table.text("term_3_remarks").nullable();
            table.json("attendance");
            table.timestamps();

            table.unique(["student_id"]);
        })
        .await?;

    tx.schema()
        .create("report_card_grades", |table| {
            table.id();
            table.foreign_id("report_card_id").constrained().cascade_on_delete();
            table.string("learning_area");
            table.integer("term_1").nullable();
            table.integer("term_2").nullable();
            table.integer("term_3").nullable();
            table.timestamps();

            table.unique(["report_card_id", "learning_area"]);
        })
        .await
}
