use app::models::{Classroom, Student, User};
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

#[laravel::test]
async fn guests_cannot_add_students(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;

    app.post(format!("/classes/{}/students", class.id))
        .form([("name", "Maria Santos")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("students", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_can_add_students_to_their_class_masterlist(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;

    let response = app
        .post(format!("/classes/{}/students", class.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", class.id))
        .form([("name", "  Maria Santos  ")])
        .await;

    let student = Student::query()
        .filter(Student::classroom_id.eq(class.id))
        .first_or_fail()
        .await?;

    assert_eq!(student.name, "Maria Santos");

    response
        .assert_redirect_back()
        .assert_session_has("status", "Maria Santos was added to the class masterlist.");

    app.get(format!("/dashboard?class={}&quarter=2", class.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("selectedClass.studentsCount", 1)
        .equals("gradebook.0.id", student.id)
        .equals("gradebook.0.name", "Maria Santos")
        .equals("gradebook.0.missing", 3);

    Ok(())
}

#[laravel::test]
async fn adding_a_student_requires_a_name(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;

    app.post(format!("/classes/{}/students", class.id))
        .acting_as(&user)
        .from(&format!("/dashboard?class={}", class.id))
        .form([("name", "   ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_count("students", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_cannot_add_students_to_another_teachers_class(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner).await?;
    let intruder = teacher("other@example.com").await?;

    app.post(format!("/classes/{}/students", class.id))
        .acting_as(&intruder)
        .from("/dashboard")
        .form([("name", "Hidden Student")])
        .await
        .assert_status(404);

    app.assert_database_count("students", 0).await;

    Ok(())
}
