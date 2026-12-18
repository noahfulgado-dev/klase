use app::models::{Classroom, User};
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

#[laravel::test]
async fn guests_cannot_add_a_class(app: Application) {
    app.post("/classes")
        .form([
            ("name", "Mathematics 9"),
            ("section", "Grade 9 - Rizal"),
            ("schoolYear", "2025-2026"),
        ])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("classrooms", 0).await;
}

#[laravel::test]
async fn teachers_can_add_a_class_to_their_workspace(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;

    let response = app
        .post("/classes")
        .acting_as(&user)
        .form([
            ("name", "  Mathematics 9  "),
            ("section", "  Grade 9 - Rizal  "),
            ("schoolYear", "  2025-2026  "),
        ])
        .await;

    let classroom = Classroom::query()
        .filter(Classroom::user_id.eq(user.id))
        .filter(Classroom::name.eq("Mathematics 9"))
        .first_or_fail()
        .await?;

    assert_eq!(classroom.section, "Grade 9 - Rizal");
    assert_eq!(classroom.school_year, "2025-2026");

    response
        .assert_redirect_to(format!("/dashboard?class={}", classroom.id))
        .assert_session_has("status", "Mathematics 9 was added to your classes.");

    app.get(format!("/dashboard?class={}", classroom.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("selectedClass.id", classroom.id)
        .equals("selectedClass.name", "Mathematics 9")
        .equals("selectedClass.section", "Grade 9 - Rizal")
        .equals("selectedClass.schoolYear", "2025-2026")
        .equals("selectedClass.studentsCount", 0);

    Ok(())
}

#[laravel::test]
async fn adding_a_class_requires_name_section_and_school_year(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;

    app.post("/classes")
        .acting_as(&user)
        .from("/dashboard")
        .form([("name", ""), ("section", ""), ("schoolYear", "")])
        .await
        .assert_redirect_back_with_errors(&["name", "section", "schoolYear"]);

    app.assert_database_count("classrooms", 0).await;

    Ok(())
}
