use app::models::{Classroom, Grade, Student, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn teacher(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Rosa Torres",
        email,
        password: "password",
    })
    .await
}

async fn classroom(user: &User, name: &str, section: &str) -> laravel::Result<Classroom> {
    create!(Classroom {
        user,
        name,
        section,
        school_year: "2025-2026",
    })
    .await
}

#[laravel::test]
async fn guests_cannot_edit_a_class_grading_system(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;

    app.put(format!("/classes/{}/grading-system", class.id))
        .form([
            ("writtenWork", "40"),
            ("performanceTask", "40"),
            ("quarterlyExam", "20"),
        ])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn teachers_can_edit_a_class_grading_system(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let rita = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;
    let mabini = classroom(&user, "Mathematics 9", "Grade 9 - Mabini").await?;
    let student = create!(Student {
        classroom: &rita,
        name: "Maria Santos",
    })
    .await?;
    create!(Grade {
        student: &student,
        quarter: 2,
        written_work: Some(80),
        performance_task: Some(90),
        quarterly_exam: Some(100),
    })
    .await?;

    app.put(format!("/classes/{}/grading-system", rita.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", rita.id))
        .form([
            ("writtenWork", "40"),
            ("performanceTask", "40"),
            ("quarterlyExam", "20"),
        ])
        .await
        .assert_redirect_back()
        .assert_session_has("status", "The grading system for this class was updated.");

    let rita = Classroom::query()
        .filter(Classroom::id.eq(rita.id))
        .first_or_fail()
        .await?;
    let mabini = Classroom::query()
        .filter(Classroom::id.eq(mabini.id))
        .first_or_fail()
        .await?;

    assert_eq!(rita.written_work_weight, 40);
    assert_eq!(rita.performance_task_weight, 40);
    assert_eq!(rita.quarterly_exam_weight, 20);
    assert_eq!(mabini.written_work_weight, 30);
    assert_eq!(mabini.performance_task_weight, 50);
    assert_eq!(mabini.quarterly_exam_weight, 20);

    app.get(format!("/dashboard?class={}&quarter=2", rita.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals(
            "gradingSystem",
            serde_json::json!({ "writtenWork": 40, "performanceTask": 40, "quarterlyExam": 20 }),
        )
        .equals("gradebook.0.finalGrade", 88)
        .equals("gradebook.0.descriptor", "Very satisfactory");

    app.get(format!("/dashboard?class={}&quarter=2", mabini.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals(
            "gradingSystem",
            serde_json::json!({ "writtenWork": 30, "performanceTask": 50, "quarterlyExam": 20 }),
        );

    Ok(())
}

#[laravel::test]
async fn class_grading_weights_must_total_100_and_stay_in_range(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;

    app.put(format!("/classes/{}/grading-system", class.id))
        .acting_as(&user)
        .from("/dashboard")
        .form([
            ("writtenWork", "40"),
            ("performanceTask", "40"),
            ("quarterlyExam", "30"),
        ])
        .await
        .assert_redirect_back_with_errors(&["writtenWork"]);

    app.put(format!("/classes/{}/grading-system", class.id))
        .acting_as(&user)
        .from("/dashboard")
        .form([
            ("writtenWork", "120"),
            ("performanceTask", ""),
            ("quarterlyExam", "-10"),
        ])
        .await
        .assert_redirect_back_with_errors(&["writtenWork", "performanceTask", "quarterlyExam"]);

    let class = Classroom::query()
        .filter(Classroom::id.eq(class.id))
        .first_or_fail()
        .await?;
    assert_eq!(class.written_work_weight, 30);
    assert_eq!(class.performance_task_weight, 50);
    assert_eq!(class.quarterly_exam_weight, 20);

    Ok(())
}

#[laravel::test]
async fn teachers_cannot_edit_another_teachers_class_grading_system(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner, "Mathematics 9", "Grade 9 - Rizal").await?;
    let intruder = teacher("other@example.com").await?;

    app.put(format!("/classes/{}/grading-system", class.id))
        .acting_as(&intruder)
        .from("/dashboard")
        .form([
            ("writtenWork", "40"),
            ("performanceTask", "40"),
            ("quarterlyExam", "20"),
        ])
        .await
        .assert_status(404);

    let class = Classroom::query()
        .filter(Classroom::id.eq(class.id))
        .first_or_fail()
        .await?;
    assert_eq!(class.written_work_weight, 30);
    assert_eq!(class.performance_task_weight, 50);
    assert_eq!(class.quarterly_exam_weight, 20);

    Ok(())
}
