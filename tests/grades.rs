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

async fn classroom(user: &User) -> laravel::Result<Classroom> {
    create!(Classroom {
        user,
        name: "Mathematics 9",
        section: "Grade 9 - Rizal",
        school_year: "2025-2026",
    })
    .await
}

async fn student(classroom: &Classroom, name: &str) -> laravel::Result<Student> {
    create!(Student { classroom, name }).await
}

#[laravel::test]
async fn guests_cannot_encode_grades(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let student = student(&class, "Maria Santos").await?;

    app.put(format!("/classes/{}/students/{}/grade", class.id, student.id))
        .form([
            ("quarter", "2"),
            ("writtenWork", "88"),
            ("performanceTask", "91"),
            ("quarterlyExam", "84"),
        ])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("grades", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_can_encode_scores_for_a_student(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let student = student(&class, "Maria Santos").await?;

    app.put(format!("/classes/{}/students/{}/grade", class.id, student.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", class.id))
        .form([
            ("quarter", "2"),
            ("writtenWork", "88"),
            ("performanceTask", "91"),
            ("quarterlyExam", "84"),
        ])
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Maria Santos's Q2 scores were saved.");

    let grade = Grade::query()
        .filter(Grade::student_id.eq(student.id))
        .filter(Grade::quarter.eq(2))
        .first_or_fail()
        .await?;
    assert_eq!(grade.written_work, Some(88));
    assert_eq!(grade.performance_task, Some(91));
    assert_eq!(grade.quarterly_exam, Some(84));

    app.get(format!("/dashboard?class={}&quarter=2", class.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("gradebook.0.writtenWork", 88)
        .equals("gradebook.0.performanceTask", 91)
        .equals("gradebook.0.quarterlyExam", 84)
        .equals("gradebook.0.finalGrade", 89)
        .equals("gradebook.0.descriptor", "Very satisfactory")
        .equals("gradebook.0.missing", 0);

    Ok(())
}

#[laravel::test]
async fn teachers_can_update_existing_scores_and_clear_a_component(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let student = student(&class, "John Reyes").await?;
    create!(Grade {
        student: &student,
        quarter: 2,
        written_work: Some(70),
        performance_task: Some(80),
        quarterly_exam: Some(90),
    })
    .await?;

    app.put(format!("/classes/{}/students/{}/grade", class.id, student.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", class.id))
        .form([
            ("quarter", "2"),
            ("writtenWork", "95"),
            ("performanceTask", ""),
            ("quarterlyExam", "90"),
        ])
        .await
        .assert_redirect_back();

    let grade = Grade::query()
        .filter(Grade::student_id.eq(student.id))
        .filter(Grade::quarter.eq(2))
        .first_or_fail()
        .await?;
    assert_eq!(grade.written_work, Some(95));
    assert_eq!(grade.performance_task, None);
    assert_eq!(grade.quarterly_exam, Some(90));
    assert_eq!(grade.missing_count(), 1);

    Ok(())
}

#[laravel::test]
async fn encoded_scores_must_be_valid(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let student = student(&class, "Maria Santos").await?;

    app.put(format!("/classes/{}/students/{}/grade", class.id, student.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", class.id))
        .form([
            ("quarter", "5"),
            ("writtenWork", "101"),
            ("performanceTask", "-1"),
            ("quarterlyExam", "100"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quarter", "writtenWork", "performanceTask"]);

    app.assert_database_count("grades", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_cannot_encode_grades_for_other_classes_or_students(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner).await?;
    let student = student(&class, "Maria Santos").await?;
    let intruder = teacher("other@example.com").await?;

    app.put(format!("/classes/{}/students/{}/grade", class.id, student.id))
        .acting_as(&intruder)
        .from("/dashboard")
        .form([
            ("quarter", "2"),
            ("writtenWork", "88"),
            ("performanceTask", "91"),
            ("quarterlyExam", "84"),
        ])
        .await
        .assert_status(404);

    let other_class = classroom(&owner).await?;

    app.put(format!("/classes/{}/students/{}/grade", other_class.id, student.id))
        .acting_as(&owner)
        .from("/dashboard")
        .form([
            ("quarter", "2"),
            ("writtenWork", "88"),
            ("performanceTask", "91"),
            ("quarterlyExam", "84"),
        ])
        .await
        .assert_status(404);

    app.assert_database_count("grades", 0).await;

    Ok(())
}
