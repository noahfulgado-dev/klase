use app::models::{Classroom, Grade, Student, User};
use laravel::model::{create, update};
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

#[laravel::test]
async fn guests_cannot_preview_a_gradebook(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;

    app.get(format!("/classes/{}/gradebook/export", class.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn teachers_can_preview_a_pdf_copy_of_their_gradebook(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;
    let maria = student(&class, "Maria Santos").await?;
    grade(&maria, 2, Some(90), Some(90), Some(90)).await?;
    let john = student(&class, "John Reyes").await?;
    grade(&john, 2, Some(88), None, Some(86)).await?;

    let response = app
        .get(format!("/classes/{}/gradebook/export?quarter=2", class.id))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            "inline; filename=\"gradebook-mathematics-9-grade-9-rizal-q2.pdf\"",
        );

    let pdf = String::from_utf8(response.bytes().to_vec()).expect("the PDF is ASCII");

    assert!(pdf.starts_with("%PDF-1.4\n"));
    assert!(pdf.ends_with("%%EOF\n"));
    assert!(pdf.contains("(Klase) Tj"));
    assert!(pdf.contains("(.) Tj"));
    assert!(pdf.contains("(ACADEMIC RECORDS) Tj"));
    assert!(pdf.contains("0.275 0.420 0.337 rg"));
    assert!(pdf.contains("Second Quarter"));
    assert!(pdf.contains("(Maria Santos) Tj"));
    assert!(pdf.contains("(John Reyes) Tj"));
    assert!(pdf.contains("(Outstanding) Tj"));
    assert!(pdf.contains("(Pending) Tj"));
    assert!(pdf.contains("Class average: 90.0"));
    assert!(pdf.contains("Encoded: 1 of 2"));

    let startxref = pdf
        .rsplit("startxref\n")
        .next()
        .and_then(|tail| tail.lines().next())
        .and_then(|offset| offset.parse::<usize>().ok())
        .expect("the PDF has a startxref offset");

    assert!(pdf[startxref..].starts_with("xref\n"));

    Ok(())
}

#[laravel::test]
async fn gradebook_pdf_uses_the_class_grading_weights(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let mut class = create!(Classroom {
        user: &user,
        name: "Science 8",
        section: "Grade 8 - Bonifacio",
        school_year: "2025-2026",
    })
    .await?;
    update!(class {
        written_work_weight: 40,
        performance_task_weight: 40,
        quarterly_exam_weight: 20,
    })
    .await?;

    let student = student(&class, "Alyssa Garcia").await?;
    grade(&student, 2, Some(80), Some(90), Some(100)).await?;

    let response = app
        .get(format!("/classes/{}/gradebook/export?quarter=2", class.id))
        .acting_as(&user)
        .await;

    response.assert_ok();

    let pdf = String::from_utf8(response.bytes().to_vec()).expect("the PDF is ASCII");

    assert!(pdf.contains("(40%) Tj"));
    assert!(pdf.contains("(20%) Tj"));
    assert!(pdf.contains("(88) Tj"));

    Ok(())
}

#[laravel::test]
async fn long_gradebooks_continue_across_pages(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;

    for index in 1..=45 {
        let student = student(&class, &format!("Student {index}")).await?;
        grade(&student, 2, Some(80), Some(80), Some(80)).await?;
    }

    let response = app
        .get(format!("/classes/{}/gradebook/export", class.id))
        .acting_as(&user)
        .await;

    response.assert_ok();

    let pdf = String::from_utf8(response.bytes().to_vec()).expect("the PDF is ASCII");

    assert!(pdf.contains("(Page 1 of 3) Tj"));
    assert!(pdf.contains("(Page 2 of 3) Tj"));
    assert!(pdf.contains("(Page 3 of 3) Tj"));
    assert!(pdf.contains("CLASS RECORD - CONTINUED"));
    assert_eq!(pdf.matches("(Klase) Tj").count(), 3);
    assert!(pdf.contains("(Student 45) Tj"));
    assert!(pdf.matches("(45) Tj").count() >= 1);
    assert!(pdf.contains("(19) Tj"));

    Ok(())
}

#[laravel::test]
async fn gradebook_pdf_handles_empty_classes_and_invalid_quarters(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user, "Mathematics 9", "Grade 9 - Rizal").await?;

    let response = app
        .get(format!("/classes/{}/gradebook/export?quarter=9", class.id))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            "inline; filename=\"gradebook-mathematics-9-grade-9-rizal-q2.pdf\"",
        );

    let pdf = String::from_utf8(response.bytes().to_vec()).expect("the PDF is ASCII");

    assert!(pdf.contains("Second Quarter"));
    assert!(pdf.contains("No students in this class yet."));

    Ok(())
}

#[laravel::test]
async fn teachers_cannot_preview_another_teachers_gradebook(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner, "Mathematics 9", "Grade 9 - Rizal").await?;
    let intruder = teacher("other@example.com").await?;

    app.get(format!("/classes/{}/gradebook/export", class.id))
        .acting_as(&intruder)
        .await
        .assert_status(404);

    Ok(())
}
