use app::models::{Classroom, Grade, Student, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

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
        school_year: "2025–2026",
    })
    .await
}

async fn student(classroom: &Classroom, name: &str) -> laravel::Result<Student> {
    create!(Student { classroom, name }).await
}

async fn grade(
    student: &Student,
    quarter: i64,
    written_work: Option<i64>,
    performance_task: Option<i64>,
    quarterly_exam: Option<i64>,
) -> laravel::Result<Grade> {
    create!(Grade {
        student,
        quarter,
        written_work,
        performance_task,
        quarterly_exam,
    })
    .await
}

async fn seeded_teacher() -> laravel::Result<User> {
    let teacher = teacher("rosa@example.com").await?;
    let class = classroom(&teacher, "Mathematics 9", "Grade 9 · Rizal").await?;

    let maria = student(&class, "Maria Santos").await?;
    grade(&maria, 1, Some(80), Some(80), Some(80)).await?;
    grade(&maria, 2, Some(90), Some(90), Some(90)).await?;

    let john = student(&class, "John Reyes").await?;
    grade(&john, 1, Some(85), Some(85), Some(85)).await?;
    grade(&john, 2, Some(88), None, Some(86)).await?;

    let angela = student(&class, "Angela Cruz").await?;
    grade(&angela, 1, Some(95), Some(95), Some(95)).await?;

    Ok(teacher)
}

#[laravel::test]
async fn guests_cannot_open_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn new_teachers_see_an_empty_dashboard(app: Application) -> laravel::Result<()> {
    let user = teacher("new@example.com").await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.email", "new@example.com")
        .satisfies("stats", |stats: Value| {
            assert_eq!(stats["students"], 0);
            assert_eq!(stats["classes"], 0);
            assert_eq!(stats["pending"], 0);
            stats["average"].is_null() && stats["averageDelta"].is_null()
        })
        .equals("classrooms", serde_json::json!([]))
        .equals("selectedClass", Value::Null)
        .equals("gradebook", serde_json::json!([]))
        .satisfies("encoding", |encoding: Value| {
            encoding == serde_json::json!({ "quarter": 2, "completed": 0, "total": 0, "percent": 0 })
        });

    Ok(())
}

#[laravel::test]
async fn the_dashboard_summarizes_the_selected_quarter(app: Application) -> laravel::Result<()> {
    let user = seeded_teacher().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("quarter", 2)
        .satisfies("stats", |stats: Value| {
            assert_eq!(stats["students"], 3);
            assert_eq!(stats["classes"], 1);
            assert_eq!(stats["pending"], 2);
            assert_eq!(stats["average"], 90.0);
            stats["averageDelta"] == 3.3
        })
        .equals(
            "encoding",
            serde_json::json!({ "quarter": 2, "completed": 1, "total": 3, "percent": 33 }),
        )
        .equals("selectedClass.name", "Mathematics 9")
        .equals("selectedClass.section", "Grade 9 · Rizal")
        .equals("selectedClass.studentsCount", 3)
        .equals("selectedClass.pending", 2)
        .satisfies("gradebook", |rows: Vec<Value>| {
            assert_eq!(rows.len(), 3);

            assert_eq!(rows[0]["name"], "Maria Santos");
            assert_eq!(rows[0]["writtenWork"], 90);
            assert_eq!(rows[0]["performanceTask"], 90);
            assert_eq!(rows[0]["quarterlyExam"], 90);
            assert_eq!(rows[0]["finalGrade"], 90);
            assert_eq!(rows[0]["descriptor"], "Outstanding");
            assert_eq!(rows[0]["missing"], 0);

            assert_eq!(rows[1]["name"], "John Reyes");
            assert_eq!(rows[1]["writtenWork"], 88);
            assert!(rows[1]["performanceTask"].is_null());
            assert_eq!(rows[1]["quarterlyExam"], 86);
            assert!(rows[1]["finalGrade"].is_null());
            assert!(rows[1]["descriptor"].is_null());
            assert_eq!(rows[1]["missing"], 1);

            assert_eq!(rows[2]["name"], "Angela Cruz");
            assert!(rows[2]["writtenWork"].is_null());
            assert!(rows[2]["performanceTask"].is_null());
            assert!(rows[2]["quarterlyExam"].is_null());
            assert!(rows[2]["finalGrade"].is_null());
            rows[2]["missing"] == 3
        });

    Ok(())
}

#[laravel::test]
async fn switching_quarter_recomputes_stats_and_clears_pending(app: Application) -> laravel::Result<()> {
    let user = seeded_teacher().await?;

    app.get("/dashboard?quarter=1")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("quarter", 1)
        .satisfies("stats", |stats: Value| {
            stats["pending"] == 0 && stats["average"] == 86.7 && stats["averageDelta"].is_null()
        })
        .satisfies("encoding", |encoding: Value| encoding["percent"] == 100)
        .equals("gradebook.1.name", "John Reyes")
        .equals("gradebook.1.finalGrade", 85)
        .equals("gradebook.1.descriptor", "Very satisfactory");

    Ok(())
}

#[laravel::test]
async fn invalid_quarter_and_class_filters_fall_back_safely(app: Application) -> laravel::Result<()> {
    let user = seeded_teacher().await?;

    for url in [
        "/dashboard?quarter=9",
        "/dashboard?quarter=abc",
        "/dashboard?class=999999",
        "/dashboard?class=abc",
    ] {
        app.get(url)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Dashboard")
            .equals("quarter", 2)
            .equals("selectedClass.name", "Mathematics 9");
    }

    Ok(())
}

#[laravel::test]
async fn grade_weights_round_to_the_nearest_whole_grade(app: Application) -> laravel::Result<()> {
    let user = teacher("weighted@example.com").await?;
    let class = classroom(&user, "Science 8", "Grade 8 · Bonifacio").await?;
    let student = student(&class, "Alyssa Garcia").await?;

    grade(&student, 2, Some(88), Some(91), Some(84)).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("gradebook.0.finalGrade", 89)
        .equals("gradebook.0.descriptor", "Very satisfactory");

    Ok(())
}

#[laravel::test]
async fn teachers_only_see_and_select_their_own_classes(app: Application) -> laravel::Result<()> {
    let owner = seeded_teacher().await?;

    let other = teacher("other@example.com").await?;
    let other_class = classroom(&other, "English 10", "Grade 10 · Sampaguita").await?;
    let other_student = student(&other_class, "Hidden Student").await?;
    grade(&other_student, 2, Some(99), Some(99), Some(99)).await?;

    let second = classroom(&owner, "Mathematics 9", "Grade 9 · Mabini").await?;
    let student = student(&second, "Andrea Lim").await?;
    grade(&student, 2, Some(84), Some(88), Some(86)).await?;

    app.get(format!("/dashboard?class={}", other_class.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .satisfies("stats", |stats: Value| stats["students"] == 4 && stats["classes"] == 2)
        .has_count("classrooms", 2)
        .equals("selectedClass.name", "Mathematics 9")
        .equals("selectedClass.section", "Grade 9 · Rizal")
        .satisfies("classrooms", |classrooms: Vec<Value>| {
            classrooms.iter().all(|classroom| classroom["id"] != other_class.id)
                && classrooms[0]["section"] == "Grade 9 · Rizal"
                && classrooms[1]["section"] == "Grade 9 · Mabini"
        })
        .satisfies("gradebook", |rows: Vec<Value>| {
            rows.iter().all(|row| row["name"] != "Hidden Student")
        });

    app.get(format!("/dashboard?class={}&quarter=2", second.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("selectedClass.section", "Grade 9 · Mabini")
        .equals("selectedClass.average", 86.0)
        .equals("selectedClass.pending", 0)
        .equals("gradebook.0.name", "Andrea Lim")
        .equals("gradebook.0.finalGrade", 86);

    Ok(())
}
