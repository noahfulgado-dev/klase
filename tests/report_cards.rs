use app::models::{Classroom, ReportCard, ReportCardGrade, Student, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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
async fn guests_cannot_open_or_save_report_cards(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    app.get("/report-cards").await.assert_redirect_to("/login");

    app.put(format!("/report-cards/{}", maria.id))
        .form([("lrn", "136501230001")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("report_cards", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_see_a_blank_report_card_for_the_first_student(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;
    let john = student(&class, "John Reyes").await?;

    app.get("/report-cards")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .has_count("classrooms", 1)
        .equals("selectedClass.id", class.id)
        .equals("selectedClass.schoolYear", "2025-2026")
        .satisfies("students", |students: Vec<Value>| {
            assert_eq!(students.len(), 2);
            assert_eq!(students[0]["name"], "Maria Santos");
            assert_eq!(students[1]["name"], "John Reyes");
            true
        })
        .equals("selectedStudent.id", maria.id)
        .equals("reportCard.lrn", Value::Null)
        .equals("reportCard.generalAverage", Value::Null)
        .equals("reportCard.template", "deped")
        .has_count("reportCard.subjects", 0)
        .has_count("reportCard.grades", 9)
        .has_count("reportCard.attendance.months", 11)
        .has_count("learningAreas", 9)
        .equals("learningAreas.0.key", "effective_communication")
        .equals("learningAreas.0.group", "core")
        .equals("learningAreas.6.key", "academic_elective_1")
        .equals("learningAreas.6.group", "elective")
        .has_count("attendanceMonths", 11)
        .equals("attendanceMonths.0", "Jun")
        .equals("attendanceMonths.10", "Apr");

    app.get(format!("/report-cards?class={}&student={}", class.id, john.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .equals("selectedStudent.name", "John Reyes");

    Ok(())
}

#[laravel::test]
async fn teachers_can_save_report_card_grades_remarks_and_attendance(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    let payload = json!({
        "lrn": "136501230001",
        "age": 14,
        "sex": "Female",
        "gradeLevel": "Grade 9",
        "track": "Academic",
        "region": "Region I",
        "division": "Pangasinan I",
        "district": "District I",
        "municipality": "Dagupan City, Pangasinan",
        "schoolName": "Dagupan City National High School",
        "term1Remarks": "Adjusting well to the new term.",
        "term2Remarks": "Consistent improvement in Mathematics.",
        "term3Remarks": "A diligent and respectful learner.",
        "attendance": {
            "months": [
                { "month": "Jun", "classDays": 20, "daysPresent": 19, "daysAbsent": 1 },
                { "month": "Jul", "classDays": 22, "daysPresent": 22, "daysAbsent": 0 }
            ]
        },
        "grades": [
            { "area": "effective_communication", "term1": 92, "term2": 94, "term3": 90 },
            { "area": "general_mathematics", "term1": 76, "term2": 74, "term3": 75 },
            { "area": "general_science", "term1": 70, "term2": 60, "term3": 65 }
        ]
    });

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(payload)
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id))
        .assert_session_has("status", "Maria Santos's report card was saved.");

    app.assert_database_count("report_cards", 1).await;
    app.assert_database_count("report_card_grades", 3).await;

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;

    assert_eq!(card.lrn.as_deref(), Some("136501230001"));
    assert_eq!(card.age, Some(14));
    assert_eq!(card.sex.as_deref(), Some("Female"));
    assert_eq!(card.grade_level.as_deref(), Some("Grade 9"));
    assert_eq!(card.track.as_deref(), Some("Academic"));
    assert_eq!(card.region.as_deref(), Some("Region I"));
    assert_eq!(card.division.as_deref(), Some("Pangasinan I"));
    assert_eq!(card.district.as_deref(), Some("District I"));
    assert_eq!(card.municipality.as_deref(), Some("Dagupan City, Pangasinan"));
    assert_eq!(card.school_name.as_deref(), Some("Dagupan City National High School"));
    assert_eq!(card.term_1_remarks.as_deref(), Some("Adjusting well to the new term."));
    assert_eq!(
        card.term_2_remarks.as_deref(),
        Some("Consistent improvement in Mathematics.")
    );
    assert_eq!(
        card.term_3_remarks.as_deref(),
        Some("A diligent and respectful learner.")
    );

    assert_eq!(card.attendance.months.len(), 11);
    assert_eq!(card.attendance.months[0].month, "Jun");
    assert_eq!(card.attendance.months[0].class_days, Some(20));
    assert_eq!(card.attendance.months[0].days_present, Some(19));
    assert_eq!(card.attendance.months[0].days_absent, Some(1));
    assert_eq!(card.attendance.months[1].month, "Jul");
    assert_eq!(card.attendance.months[1].class_days, Some(22));
    assert_eq!(card.attendance.months[2].month, "Aug");
    assert_eq!(card.attendance.months[2].class_days, None);

    let grades = ReportCardGrade::query()
        .filter(ReportCardGrade::report_card_id.eq(card.id))
        .get()
        .await?;
    assert_eq!(grades.len(), 3);

    let science = grades
        .iter()
        .find(|grade| grade.learning_area == "general_science")
        .expect("general science grade was saved");
    assert_eq!(science.final_grade(), Some(65));
    assert_eq!(science.remarks(), Some("Failed"));

    app.get(format!("/report-cards?class={}&student={}", class.id, maria.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .equals("reportCard.lrn", "136501230001")
        .equals("reportCard.age", 14)
        .equals("reportCard.term2Remarks", "Consistent improvement in Mathematics.")
        .has_count("reportCard.attendance.months", 11)
        .equals("reportCard.attendance.months.0.classDays", 20)
        .equals("reportCard.generalAverage", 77)
        .equals("reportCard.grades.0.finalGrade", 92)
        .equals("reportCard.grades.0.remarks", "Passed")
        .equals("reportCard.grades.2.finalGrade", 75)
        .equals("reportCard.grades.2.remarks", "Passed")
        .equals("reportCard.grades.3.finalGrade", 65)
        .equals("reportCard.grades.3.remarks", "Failed");

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "lrn": "   ",
            "term1Remarks": "   ",
            "grades": [
                { "area": "effective_communication", "term1": 80, "term2": 80, "term3": 80 }
            ]
        }))
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id))
        .assert_session_has("status", "Maria Santos's report card was saved.");

    app.assert_database_count("report_cards", 1).await;
    app.assert_database_count("report_card_grades", 3).await;

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;
    assert_eq!(card.lrn, None);
    assert_eq!(card.term_1_remarks, None);

    let grades = ReportCardGrade::query()
        .filter(ReportCardGrade::report_card_id.eq(card.id))
        .get()
        .await?;
    let communication = grades
        .iter()
        .find(|grade| grade.learning_area == "effective_communication")
        .expect("effective communication grade was updated");
    assert_eq!(communication.term_1, Some(80));
    assert_eq!(communication.final_grade(), Some(80));

    Ok(())
}

#[laravel::test]
async fn report_card_input_is_validated(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "age": 200,
            "lrn": "123456789012345678901234567890123456789012345678901",
            "attendance": {
                "months": [
                    { "month": "Jun", "classDays": 400, "daysPresent": -1, "daysAbsent": 0 }
                ]
            },
            "grades": [
                { "area": "effective_communication", "term1": 120, "term2": 80, "term3": -5 }
            ]
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&[
            "age",
            "lrn",
            "attendance.months.0.classDays",
            "attendance.months.0.daysPresent",
            "grades.0.term1",
            "grades.0.term3",
        ]);

    app.assert_database_count("report_cards", 0).await;
    app.assert_database_count("report_card_grades", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_can_save_the_klase_template_with_custom_subjects(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "klase",
            "schoolName": "Dagupan City National High School",
            "subjects": ["Research", "Robotics", "  Research  ", "General Mathematics"],
            "grades": [
                { "area": "effective_communication", "term1": 90, "term2": 90, "term3": 90 },
                { "area": "general_mathematics", "term1": 80, "term2": 80, "term3": 80 },
                { "area": "Research", "term1": 86, "term2": 88, "term3": 90 },
                { "area": "Robotics", "term1": 70, "term2": 70, "term3": 70 }
            ]
        }))
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id));

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;
    assert_eq!(card.template, "klase");
    assert_eq!(card.subjects.0, vec!["Research".to_string(), "Robotics".to_string()]);

    let grades = ReportCardGrade::query()
        .filter(ReportCardGrade::report_card_id.eq(card.id))
        .get()
        .await?;
    assert_eq!(grades.len(), 4);
    let research = grades
        .iter()
        .find(|grade| grade.learning_area == "Research")
        .expect("custom subject grade was saved");
    assert_eq!(research.final_grade(), Some(88));

    app.get(format!("/report-cards?class={}&student={}", class.id, maria.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .equals("reportCard.template", "klase")
        .equals("reportCard.schoolName", "Dagupan City National High School")
        .has_count("reportCard.subjects", 2)
        .equals("reportCard.subjects.0", "Research")
        .equals("reportCard.subjects.1", "Robotics")
        .has_count("reportCard.grades", 11)
        .equals("reportCard.grades.9.area", "Research")
        .equals("reportCard.grades.9.finalGrade", 88)
        .equals("reportCard.grades.9.remarks", "Passed")
        .equals("reportCard.grades.10.area", "Robotics")
        .equals("reportCard.grades.10.remarks", "Failed")
        .equals("reportCard.generalAverage", 82);

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "klase",
            "subjects": ["Robotics"],
            "grades": [
                { "area": "Robotics", "term1": 95, "term2": 95, "term3": 95 }
            ]
        }))
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id));

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;
    assert_eq!(card.subjects.0, vec!["Robotics".to_string()]);

    let grades = ReportCardGrade::query()
        .filter(ReportCardGrade::report_card_id.eq(card.id))
        .get()
        .await?;
    assert_eq!(grades.len(), 3);
    assert!(grades.iter().all(|grade| grade.learning_area != "Research"));
    let robotics = grades
        .iter()
        .find(|grade| grade.learning_area == "Robotics")
        .expect("remaining custom subject grade was updated");
    assert_eq!(robotics.final_grade(), Some(95));

    Ok(())
}

#[laravel::test]
async fn teachers_can_rename_and_remove_default_subjects(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;
    let redirect = format!("/report-cards?class={}&student={}", class.id, maria.id);

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "klase",
            "removedSubjects": ["general_science", "general_science", "not_a_subject"],
            "subjectNames": {
                "general_mathematics": "  Math 9  ",
                "effective_communication": "General Mathematics",
                "general_science": "Science",
                "not_a_subject": "Nope",
                "kasaysayan_at_lipunan": "   "
            },
            "grades": [
                { "area": "effective_communication", "term1": 90, "term2": 90, "term3": 90 },
                { "area": "general_mathematics", "term1": 80, "term2": 82, "term3": 84 },
                { "area": "general_science", "term1": 60, "term2": 60, "term3": 60 }
            ]
        }))
        .await
        .assert_redirect_to(&redirect);

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;
    assert_eq!(card.removed_subjects.0, vec!["general_science".to_string()]);
    assert_eq!(card.subject_names.0.len(), 1);
    assert_eq!(
        card.subject_names.0.get("general_mathematics").map(String::as_str),
        Some("Math 9")
    );

    app.get(&redirect)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .has_count("reportCard.removedSubjects", 1)
        .equals("reportCard.removedSubjects.0", "general_science")
        .satisfies("reportCard.subjectNames", |names: Value| {
            assert_eq!(names["general_mathematics"], "Math 9");
            assert!(names.get("general_science").is_none());
            assert_eq!(names.as_object().map(|map| map.len()), Some(1));
            true
        })
        .equals("reportCard.grades.3.finalGrade", 60)
        .equals("reportCard.generalAverage", 86);

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "klase",
            "removedSubjects": [],
            "subjectNames": {},
            "grades": []
        }))
        .await
        .assert_redirect_to(&redirect);

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(maria.id))
        .first_or_fail()
        .await?;
    assert!(card.removed_subjects.0.is_empty());
    assert!(card.subject_names.0.is_empty());

    app.get(&redirect)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .has_count("reportCard.removedSubjects", 0)
        .has_count("reportCard.subjectNames", 0)
        .equals("reportCard.generalAverage", 77);

    Ok(())
}

#[laravel::test]
async fn report_card_template_and_subjects_are_validated(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "unknown",
            "subjects": ["x".repeat(101)],
            "removedSubjects": ["x".repeat(51)]
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["template", "subjects.0", "removedSubjects.0"]);

    app.assert_database_count("report_cards", 0).await;

    Ok(())
}

#[laravel::test]
async fn teachers_cannot_touch_report_cards_outside_their_classes(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner).await?;
    let maria = student(&class, "Maria Santos").await?;
    let intruder = teacher("other@example.com").await?;

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&intruder)
        .json(json!({ "lrn": "136501230001" }))
        .await
        .assert_status(404);

    app.get(format!("/report-cards?class={}&student={}", class.id, maria.id))
        .acting_as(&intruder)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ReportCards")
        .has_count("classrooms", 0)
        .equals("selectedClass", Value::Null)
        .has_count("students", 0)
        .equals("selectedStudent", Value::Null)
        .equals("reportCard", Value::Null);

    app.assert_database_count("report_cards", 0).await;

    Ok(())
}

#[laravel::test]
async fn guests_and_other_teachers_cannot_open_report_card_pdfs(app: Application) -> laravel::Result<()> {
    let owner = teacher("rosa@example.com").await?;
    let class = classroom(&owner).await?;
    let maria = student(&class, "Maria Santos").await?;
    let intruder = teacher("other@example.com").await?;

    app.get(format!("/report-cards/{}/pdf", maria.id))
        .await
        .assert_redirect_to("/login");

    app.get(format!("/report-cards/{}/pdf", maria.id))
        .acting_as(&intruder)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn teachers_can_open_a_deped_report_card_pdf_in_a_new_tab(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    let response = app
        .get(format!("/report-cards/{}/pdf", maria.id))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            "inline; filename=\"report-card-maria-santos-deped.pdf\"",
        );

    let pdf = String::from_utf8_lossy(response.bytes()).into_owned();

    assert!(pdf.starts_with("%PDF-1.4\n"));
    assert!(pdf.ends_with("%%EOF\n"));
    assert!(pdf.contains("/MediaBox [0 0 595 842]"));
    assert!(pdf.contains("/Count 2"));
    assert!(pdf.contains("(Republic of the Philippines) Tj"));
    assert!(pdf.contains("LEARNER'S PERFORMANCE REPORT"));
    assert!(pdf.contains("(Maria Santos) Tj"));
    assert!(pdf.contains("(Grade 9 - Rizal) Tj"));
    assert!(pdf.contains("(Region I) Tj"));
    assert!(pdf.contains("(Municipality/City, Province) Tj"));
    assert!(pdf.contains("ATTENDANCE RECORD"));
    assert!(pdf.contains("TEACHER'S COMMENTS/REMARKS"));

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "lrn": "136501230001",
            "age": 14,
            "sex": "Female",
            "gradeLevel": "Grade 9",
            "track": "Academic",
            "region": "Region I",
            "division": "Pangasinan I",
            "district": "District I",
            "municipality": "Dagupan City, Pangasinan",
            "schoolName": "Dagupan City National High School",
            "term1Remarks": "Adjusting well to the new term.",
            "term2Remarks": "Consistent improvement in Mathematics.",
            "term3Remarks": "A diligent and respectful learner.",
            "removedSubjects": ["general_science"],
            "subjectNames": { "general_mathematics": "Math 9" },
            "attendance": {
                "months": [
                    { "month": "Jun", "classDays": 20, "daysPresent": 19, "daysAbsent": 1 },
                    { "month": "Jul", "classDays": 22, "daysPresent": 22, "daysAbsent": 0 }
                ]
            },
            "grades": [
                { "area": "effective_communication", "term1": 92, "term2": 94, "term3": 90 },
                { "area": "general_mathematics", "term1": 81, "term2": 83, "term3": 85 },
                { "area": "general_science", "term1": 70, "term2": 70, "term3": 70 }
            ]
        }))
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id));

    let response = app
        .get(format!("/report-cards/{}/pdf", maria.id))
        .acting_as(&user)
        .await;
    response.assert_ok();
    let pdf = String::from_utf8_lossy(response.bytes()).into_owned();

    assert!(pdf.contains("(Dagupan City National High School) Tj"));
    assert!(pdf.contains("(Pangasinan I) Tj"));
    assert!(pdf.contains("(District I) Tj"));
    assert!(pdf.contains("(Dagupan City, Pangasinan) Tj"));
    assert!(pdf.contains("(Math 9) Tj"));
    assert!(!pdf.contains("(General Science) Tj"));
    assert!(pdf.contains("(92) Tj"));
    assert!(pdf.contains("(83) Tj"));
    assert!(pdf.contains("(General Average) Tj"));
    assert!(pdf.contains("(Adjusting well to the new term.) Tj"));
    assert!(pdf.contains("(A diligent and respectful learner.) Tj"));
    assert!(pdf.contains("(19) Tj"));
    assert!(pdf.contains("(22) Tj"));
    assert!(pdf.contains("/Count 2"));

    Ok(())
}

#[laravel::test]
async fn teachers_can_open_a_klase_report_card_pdf_with_custom_subjects(app: Application) -> laravel::Result<()> {
    let user = teacher("rosa@example.com").await?;
    let class = classroom(&user).await?;
    let maria = student(&class, "Maria Santos").await?;

    app.put(format!("/report-cards/{}", maria.id))
        .acting_as(&user)
        .json(json!({
            "template": "klase",
            "lrn": "136501230001",
            "schoolName": "Dagupan City National High School",
            "removedSubjects": ["general_science"],
            "subjectNames": { "general_mathematics": "Math 9" },
            "subjects": ["Research", "Robotics"],
            "grades": [
                { "area": "effective_communication", "term1": 90, "term2": 92, "term3": 94 },
                { "area": "general_mathematics", "term1": 80, "term2": 82, "term3": 84 },
                { "area": "Research", "term1": 86, "term2": 88, "term3": 90 },
                { "area": "Robotics", "term1": 70, "term2": 70, "term3": 70 }
            ]
        }))
        .await
        .assert_redirect_to(format!("/report-cards?class={}&student={}", class.id, maria.id));

    let response = app
        .get(format!("/report-cards/{}/pdf", maria.id))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            "inline; filename=\"report-card-maria-santos-klase.pdf\"",
        );

    let pdf = String::from_utf8_lossy(response.bytes()).into_owned();

    assert!(pdf.starts_with("%PDF-1.4\n"));
    assert!(pdf.ends_with("%%EOF\n"));
    assert!(pdf.contains("/MediaBox [0 0 595 842]"));
    assert!(pdf.contains("/Count 2"));
    assert!(pdf.contains("(Klase) Tj"));
    assert!(pdf.contains("(.) Tj"));
    assert!(pdf.contains("(ACADEMIC RECORDS) Tj"));
    assert!(pdf.contains("(Dagupan City National High School) Tj"));
    assert!(pdf.contains("(Math 9) Tj"));
    assert!(!pdf.contains("(General Science) Tj"));
    assert!(pdf.contains("(Additional Subjects) Tj"));
    assert!(pdf.contains("(Research) Tj"));
    assert!(pdf.contains("(Robotics) Tj"));
    assert!(pdf.contains("(88) Tj"));
    assert!(pdf.contains("(Failed) Tj"));
    assert!(pdf.contains("(General Average) Tj"));

    Ok(())
}
