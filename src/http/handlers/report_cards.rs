use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{
    ATTENDANCE_MONTHS, Attendance, AttendanceMonth, Classroom, LEARNING_AREAS, LearningAreaGroup,
    REPORT_CARD_TEMPLATE_DEPED, REPORT_CARD_TEMPLATE_KLASE, REPORT_CARD_TEMPLATES, ReportCard, ReportCardGrade,
    Student, User,
};
use crate::support::report_card_pdf::{
    AttendanceRow, GradeGroup, GradeRow, ReportCardPdfData, render as render_report_card_pdf,
};

#[laravel::query]
pub struct ReportCardQuery {
    class: Option<u64>,
    student: Option<u64>,
}

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct GradeInput {
    #[validate(required, max_length(50))]
    area: String,
    #[validate(between(0, 100))]
    term_1: Option<i64>,
    #[validate(between(0, 100))]
    term_2: Option<i64>,
    #[validate(between(0, 100))]
    term_3: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReportCard {
    #[validate(max_length(50))]
    lrn: Option<String>,
    #[validate(between(0, 150))]
    age: Option<i64>,
    #[validate(max_length(50))]
    sex: Option<String>,
    #[validate(max_length(50))]
    grade_level: Option<String>,
    #[validate(max_length(100))]
    track: Option<String>,
    #[validate(max_length(100))]
    region: Option<String>,
    #[validate(max_length(200))]
    division: Option<String>,
    #[validate(max_length(200))]
    district: Option<String>,
    #[validate(max_length(200))]
    municipality: Option<String>,
    #[validate(max_length(255))]
    school_name: Option<String>,
    #[validate(max_length(20), one_of(["deped", "klase"]))]
    template: Option<String>,
    #[serde(default)]
    #[validate(max_items(20), each(max_length(100)))]
    subjects: Vec<String>,
    #[serde(default)]
    #[validate(max_items(20), each(max_length(50)))]
    removed_subjects: Vec<String>,
    #[serde(default)]
    subject_names: HashMap<String, Option<String>>,
    #[validate(max_length(2000))]
    term_1_remarks: Option<String>,
    #[validate(max_length(2000))]
    term_2_remarks: Option<String>,
    #[validate(max_length(2000))]
    term_3_remarks: Option<String>,
    attendance: Option<Attendance>,
    #[serde(default)]
    #[validate(max_items(20))]
    grades: Vec<GradeInput>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClassroomSummary {
    id: u64,
    name: String,
    section: String,
    school_year: String,
    students_count: usize,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StudentSummary {
    id: u64,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GradeEntry {
    area: String,
    term_1: Option<i64>,
    term_2: Option<i64>,
    term_3: Option<i64>,
    final_grade: Option<i64>,
    remarks: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportCardData {
    lrn: Option<String>,
    age: Option<i64>,
    sex: Option<String>,
    grade_level: Option<String>,
    track: Option<String>,
    region: Option<String>,
    division: Option<String>,
    district: Option<String>,
    municipality: Option<String>,
    school_name: Option<String>,
    template: String,
    subjects: Vec<String>,
    removed_subjects: Vec<String>,
    subject_names: HashMap<String, String>,
    term_1_remarks: Option<String>,
    term_2_remarks: Option<String>,
    term_3_remarks: Option<String>,
    attendance: Attendance,
    grades: Vec<GradeEntry>,
    general_average: Option<i64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ReportCardQuery>,
) -> laravel::Result<Page> {
    let classrooms = Classroom::query()
        .filter(Classroom::user_id.eq(user.id))
        .with(Classroom::students)
        .order_by(Classroom::id.asc())
        .get()
        .await?;

    let summaries: Vec<ClassroomSummary> = classrooms
        .iter()
        .map(|classroom| ClassroomSummary {
            id: classroom.id,
            name: classroom.name.clone(),
            section: classroom.section.clone(),
            school_year: classroom.school_year.clone(),
            students_count: classroom.students.len(),
        })
        .collect();

    let selected_class = query
        .class
        .and_then(|id| classrooms.iter().find(|classroom| classroom.id == id))
        .or_else(|| classrooms.first());

    let selected_summary = selected_class.and_then(|classroom| {
        summaries
            .iter()
            .find(|summary| summary.id == classroom.id)
            .map(|summary| ClassroomSummary {
                id: summary.id,
                name: summary.name.clone(),
                section: summary.section.clone(),
                school_year: summary.school_year.clone(),
                students_count: summary.students_count,
            })
    });

    let students: Vec<StudentSummary> = selected_class
        .map(|classroom| {
            let mut members: Vec<&Student> = classroom.students.iter().collect();
            members.sort_by_key(|student| student.id);

            members
                .into_iter()
                .map(|student| StudentSummary {
                    id: student.id,
                    name: student.name.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    let selected_student = students
        .iter()
        .find(|student| Some(student.id) == query.student)
        .or_else(|| students.first())
        .cloned();

    let report_card = match &selected_student {
        Some(student) => {
            let card = ReportCard::query()
                .filter(ReportCard::student_id.eq(student.id))
                .first()
                .await?;
            let grades = match &card {
                Some(card) => {
                    ReportCardGrade::query()
                        .filter(ReportCardGrade::report_card_id.eq(card.id))
                        .get()
                        .await?
                }
                None => Vec::new(),
            };

            Some(report_card_data(card.as_ref(), &grades))
        }
        None => None,
    };

    let learning_areas = LEARNING_AREAS.to_vec();
    let attendance_months = ATTENDANCE_MONTHS.to_vec();

    Ok(inertia::render(
        "ReportCards",
        props! {
            classrooms => summaries,
            selectedClass => selected_summary,
            students => students,
            selectedStudent => selected_student,
            reportCard => report_card,
            learningAreas => learning_areas,
            attendanceMonths => attendance_months,
        },
    ))
}

pub async fn pdf(Authenticated(user): Authenticated<User>, student: Student) -> laravel::Result<Response> {
    let classroom = Classroom::query()
        .filter(Classroom::id.eq(student.classroom_id))
        .first_or_fail()
        .await?;

    if classroom.user_id != user.id {
        return Err(laravel::abort(404));
    }

    let card = ReportCard::query()
        .filter(ReportCard::student_id.eq(student.id))
        .first()
        .await?;
    let grades = match &card {
        Some(card) => {
            ReportCardGrade::query()
                .filter(ReportCardGrade::report_card_id.eq(card.id))
                .get()
                .await?
        }
        None => Vec::new(),
    };

    let data = report_card_data(card.as_ref(), &grades);
    let pdf_data = report_card_pdf_data(&data, &student, &classroom, &user);
    let bytes = render_report_card_pdf(&pdf_data);
    let template = if data.template == REPORT_CARD_TEMPLATE_KLASE {
        REPORT_CARD_TEMPLATE_KLASE
    } else {
        REPORT_CARD_TEMPLATE_DEPED
    };
    let slug = file_slug(&student.name);
    let student_part = if slug.is_empty() { "student".to_string() } else { slug };
    let filename = format!("report-card-{student_part}-{template}.pdf");

    Ok(Response::new(bytes)
        .with_header("content-type", "application/pdf")
        .with_header("content-disposition", format!("inline; filename=\"{filename}\"")))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    student: Student,
    Valid(input): Valid<UpdateReportCard>,
) -> laravel::Result<Redirect> {
    let classroom = Classroom::query()
        .filter(Classroom::id.eq(student.classroom_id))
        .first_or_fail()
        .await?;

    if classroom.user_id != user.id {
        return Err(laravel::abort(404));
    }

    let UpdateReportCard {
        lrn,
        age,
        sex,
        grade_level,
        track,
        region,
        division,
        district,
        municipality,
        school_name,
        template,
        subjects,
        removed_subjects,
        subject_names,
        term_1_remarks,
        term_2_remarks,
        term_3_remarks,
        attendance,
        grades,
    } = input;

    let lrn = clean_optional(lrn);
    let sex = clean_optional(sex);
    let grade_level = clean_optional(grade_level);
    let track = clean_optional(track);
    let region = clean_optional(region);
    let division = clean_optional(division);
    let district = clean_optional(district);
    let municipality = clean_optional(municipality);
    let school_name = clean_optional(school_name);
    let template = template
        .filter(|value| REPORT_CARD_TEMPLATES.contains(&value.as_str()))
        .unwrap_or_else(|| REPORT_CARD_TEMPLATE_DEPED.to_string());
    let subjects = clean_subjects(subjects);
    let removed_subjects = clean_removed_subjects(removed_subjects);
    let subject_names = clean_subject_names(
        subject_names
            .into_iter()
            .map(|(key, value)| (key, value.unwrap_or_default()))
            .collect(),
        &removed_subjects,
        &subjects,
    );
    let term_1_remarks = clean_optional(term_1_remarks);
    let term_2_remarks = clean_optional(term_2_remarks);
    let term_3_remarks = clean_optional(term_3_remarks);
    let attendance = attendance
        .as_ref()
        .map(|attendance| canonical_attendance(&attendance.months))
        .unwrap_or_else(Attendance::blank);

    let existing = ReportCard::query()
        .filter(ReportCard::student_id.eq(student.id))
        .first()
        .await?;

    let report_card = match existing {
        Some(mut report_card) => {
            update!(report_card {
                lrn: lrn,
                age: age,
                sex: sex,
                grade_level: grade_level,
                track: track,
                region: region,
                division: division,
                district: district,
                municipality: municipality,
                school_name: school_name,
                template: template.clone(),
                subjects: subjects.clone(),
                removed_subjects: removed_subjects.clone(),
                subject_names: subject_names.clone(),
                term_1_remarks: term_1_remarks,
                term_2_remarks: term_2_remarks,
                term_3_remarks: term_3_remarks,
                attendance: attendance,
            })
            .await?;
            report_card
        }
        None => {
            create!(ReportCard {
                student: &student,
                lrn: lrn,
                age: age,
                sex: sex,
                grade_level: grade_level,
                track: track,
                region: region,
                division: division,
                district: district,
                municipality: municipality,
                school_name: school_name,
                template: template.clone(),
                subjects: subjects.clone(),
                removed_subjects: removed_subjects.clone(),
                subject_names: subject_names.clone(),
                term_1_remarks: term_1_remarks,
                term_2_remarks: term_2_remarks,
                term_3_remarks: term_3_remarks,
                attendance: attendance,
            })
            .await?
        }
    };

    let existing_grades = ReportCardGrade::query()
        .filter(ReportCardGrade::report_card_id.eq(report_card.id))
        .get()
        .await?;

    for area in LEARNING_AREAS.iter() {
        let Some(grade_input) = grades.iter().rev().find(|grade| grade.area == area.key) else {
            continue;
        };

        match existing_grades.iter().find(|grade| grade.learning_area == area.key) {
            Some(grade) => {
                let mut grade = grade.clone();
                update!(grade {
                    term_1: grade_input.term_1,
                    term_2: grade_input.term_2,
                    term_3: grade_input.term_3,
                })
                .await?;
            }
            None => {
                create!(ReportCardGrade {
                    report_card: &report_card,
                    learning_area: area.key,
                    term_1: grade_input.term_1,
                    term_2: grade_input.term_2,
                    term_3: grade_input.term_3,
                })
                .await?;
            }
        }
    }

    for subject in subjects.iter() {
        let Some(grade_input) = grades.iter().rev().find(|grade| grade.area == *subject) else {
            continue;
        };

        match existing_grades.iter().find(|grade| grade.learning_area == *subject) {
            Some(grade) => {
                let mut grade = grade.clone();
                update!(grade {
                    term_1: grade_input.term_1,
                    term_2: grade_input.term_2,
                    term_3: grade_input.term_3,
                })
                .await?;
            }
            None => {
                create!(ReportCardGrade {
                    report_card: &report_card,
                    learning_area: subject.clone(),
                    term_1: grade_input.term_1,
                    term_2: grade_input.term_2,
                    term_3: grade_input.term_3,
                })
                .await?;
            }
        }
    }

    for grade in &existing_grades {
        let is_canonical = LEARNING_AREAS.iter().any(|area| area.key == grade.learning_area);
        let is_subject = subjects.iter().any(|subject| subject == &grade.learning_area);

        if !is_canonical && !is_subject {
            grade.clone().delete().await?;
        }
    }

    Ok(
        Redirect::to(format!("/report-cards?class={}&student={}", classroom.id, student.id))
            .with("status", format!("{}'s report card was saved.", student.name)),
    )
}

fn report_card_pdf_data(
    data: &ReportCardData,
    student: &Student,
    classroom: &Classroom,
    teacher: &User,
) -> ReportCardPdfData {
    let grade_row = |area_key: &str, name: String, group: GradeGroup, subgroup: Option<String>| -> GradeRow {
        let entry = data.grades.iter().find(|entry| entry.area == area_key);

        GradeRow {
            name,
            group,
            subgroup,
            term_1: entry.and_then(|entry| entry.term_1),
            term_2: entry.and_then(|entry| entry.term_2),
            term_3: entry.and_then(|entry| entry.term_3),
            final_grade: entry.and_then(|entry| entry.final_grade),
            remarks: entry.and_then(|entry| entry.remarks).map(str::to_string),
        }
    };

    let mut grades: Vec<GradeRow> = LEARNING_AREAS
        .iter()
        .filter(|area| !data.removed_subjects.iter().any(|key| key == area.key))
        .map(|area| {
            let name = data
                .subject_names
                .get(area.key)
                .cloned()
                .unwrap_or_else(|| area.name.to_string());
            let group = match area.group {
                LearningAreaGroup::Core => GradeGroup::Core,
                LearningAreaGroup::Elective => GradeGroup::Elective,
            };

            grade_row(area.key, name, group, area.subgroup.map(str::to_string))
        })
        .collect();

    if data.template == REPORT_CARD_TEMPLATE_KLASE {
        for subject in &data.subjects {
            grades.push(grade_row(subject, subject.clone(), GradeGroup::Custom, None));
        }
    }

    let attendance = data
        .attendance
        .months
        .iter()
        .map(|month| AttendanceRow {
            month: month.month.clone(),
            class_days: month.class_days,
            days_present: month.days_present,
            days_absent: month.days_absent,
        })
        .collect();

    ReportCardPdfData {
        template: data.template.clone(),
        student_name: student.name.clone(),
        section: classroom.section.clone(),
        school_year: classroom.school_year.clone(),
        adviser: teacher.name.trim().to_uppercase(),
        region: data.region.clone().unwrap_or_default(),
        division: data.division.clone().unwrap_or_default(),
        district: data.district.clone().unwrap_or_default(),
        municipality: data.municipality.clone().unwrap_or_default(),
        school_name: data.school_name.clone().unwrap_or_default(),
        lrn: data.lrn.clone().unwrap_or_default(),
        age: data.age.map(|value| value.to_string()).unwrap_or_default(),
        sex: data.sex.clone().unwrap_or_default(),
        grade_level: data.grade_level.clone().unwrap_or_default(),
        track: data.track.clone().unwrap_or_default(),
        term_1_remarks: data.term_1_remarks.clone().unwrap_or_default(),
        term_2_remarks: data.term_2_remarks.clone().unwrap_or_default(),
        term_3_remarks: data.term_3_remarks.clone().unwrap_or_default(),
        attendance,
        grades,
        general_average: data.general_average,
    }
}

fn file_slug(text: &str) -> String {
    let mut result = String::new();

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('-') {
            result.push('-');
        }
    }

    result.trim_end_matches('-').to_string()
}

fn report_card_data(card: Option<&ReportCard>, grades: &[ReportCardGrade]) -> ReportCardData {
    let subjects = card
        .map(|card| clean_subjects(card.subjects.0.clone()))
        .unwrap_or_default();
    let removed_subjects = card
        .map(|card| clean_removed_subjects(card.removed_subjects.0.clone()))
        .unwrap_or_default();
    let subject_names = card
        .map(|card| clean_subject_names(card.subject_names.0.clone(), &removed_subjects, &subjects))
        .unwrap_or_default();
    let template = card
        .map(|card| card.template.clone())
        .filter(|value| REPORT_CARD_TEMPLATES.contains(&value.as_str()))
        .unwrap_or_else(|| REPORT_CARD_TEMPLATE_DEPED.to_string());

    let mut entries: Vec<GradeEntry> = LEARNING_AREAS
        .iter()
        .map(|area| {
            let grade = grades.iter().find(|grade| grade.learning_area == area.key);

            GradeEntry {
                area: area.key.to_string(),
                term_1: grade.and_then(|grade| grade.term_1),
                term_2: grade.and_then(|grade| grade.term_2),
                term_3: grade.and_then(|grade| grade.term_3),
                final_grade: grade.and_then(ReportCardGrade::final_grade),
                remarks: grade.and_then(ReportCardGrade::remarks),
            }
        })
        .collect();

    entries.extend(subjects.iter().map(|subject| {
        let grade = grades.iter().find(|grade| grade.learning_area == *subject);

        GradeEntry {
            area: subject.clone(),
            term_1: grade.and_then(|grade| grade.term_1),
            term_2: grade.and_then(|grade| grade.term_2),
            term_3: grade.and_then(|grade| grade.term_3),
            final_grade: grade.and_then(ReportCardGrade::final_grade),
            remarks: grade.and_then(ReportCardGrade::remarks),
        }
    }));

    let finals: Vec<i64> = entries
        .iter()
        .filter(|entry| !removed_subjects.iter().any(|key| key == &entry.area))
        .filter_map(|entry| entry.final_grade)
        .collect();
    let general_average = (!finals.is_empty()).then(|| {
        let sum: i64 = finals.iter().sum();

        (sum as f64 / finals.len() as f64).round() as i64
    });

    ReportCardData {
        lrn: card.and_then(|card| card.lrn.clone()),
        age: card.and_then(|card| card.age),
        sex: card.and_then(|card| card.sex.clone()),
        grade_level: card.and_then(|card| card.grade_level.clone()),
        track: card.and_then(|card| card.track.clone()),
        region: card.and_then(|card| card.region.clone()),
        division: card.and_then(|card| card.division.clone()),
        district: card.and_then(|card| card.district.clone()),
        municipality: card.and_then(|card| card.municipality.clone()),
        school_name: card.and_then(|card| card.school_name.clone()),
        template,
        subjects,
        removed_subjects,
        subject_names,
        term_1_remarks: card.and_then(|card| card.term_1_remarks.clone()),
        term_2_remarks: card.and_then(|card| card.term_2_remarks.clone()),
        term_3_remarks: card.and_then(|card| card.term_3_remarks.clone()),
        attendance: card
            .map(|card| canonical_attendance(&card.attendance.months))
            .unwrap_or_else(Attendance::blank),
        grades: entries,
        general_average,
    }
}

fn canonical_attendance(months: &[AttendanceMonth]) -> Attendance {
    Attendance {
        months: ATTENDANCE_MONTHS
            .iter()
            .enumerate()
            .map(|(index, month)| {
                let source = months
                    .iter()
                    .find(|entry| entry.month.eq_ignore_ascii_case(month))
                    .or_else(|| months.get(index));

                AttendanceMonth {
                    month: (*month).to_string(),
                    class_days: source.and_then(|entry| entry.class_days),
                    days_present: source.and_then(|entry| entry.days_present),
                    days_absent: source.and_then(|entry| entry.days_absent),
                }
            })
            .collect(),
    }
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn clean_subjects(subjects: Vec<String>) -> Vec<String> {
    let mut cleaned: Vec<String> = Vec::new();

    for subject in subjects {
        let name = subject.trim().to_string();

        if name.is_empty() || name.chars().count() > 100 {
            continue;
        }

        if LEARNING_AREAS
            .iter()
            .any(|area| area.key.eq_ignore_ascii_case(&name) || area.name.eq_ignore_ascii_case(&name))
        {
            continue;
        }

        if cleaned.iter().any(|existing| existing.eq_ignore_ascii_case(&name)) {
            continue;
        }

        cleaned.push(name);

        if cleaned.len() == 20 {
            break;
        }
    }

    cleaned
}

fn clean_removed_subjects(subjects: Vec<String>) -> Vec<String> {
    let mut cleaned: Vec<String> = Vec::new();

    for subject in subjects {
        let key = subject.trim();

        if !LEARNING_AREAS.iter().any(|area| area.key == key) {
            continue;
        }

        if cleaned.iter().any(|existing| existing == key) {
            continue;
        }

        cleaned.push(key.to_string());
    }

    cleaned
}

fn clean_subject_names(
    names: HashMap<String, String>,
    removed_subjects: &[String],
    custom_subjects: &[String],
) -> HashMap<String, String> {
    let mut cleaned = HashMap::new();
    let mut used: Vec<String> = custom_subjects.iter().map(|subject| subject.to_lowercase()).collect();

    for area in LEARNING_AREAS.iter() {
        if removed_subjects.iter().any(|key| key == area.key) {
            continue;
        }

        let Some(candidate) = names.get(area.key) else {
            continue;
        };

        let candidate = candidate.trim();

        if candidate.is_empty() || candidate.chars().count() > 100 {
            continue;
        }

        if candidate.eq_ignore_ascii_case(area.name) {
            continue;
        }

        if LEARNING_AREAS
            .iter()
            .any(|other| other.key.eq_ignore_ascii_case(candidate) || other.name.eq_ignore_ascii_case(candidate))
        {
            continue;
        }

        let lowered = candidate.to_lowercase();

        if used.contains(&lowered) {
            continue;
        }

        used.push(lowered);
        cleaned.insert(area.key.to_string(), candidate.to_string());
    }

    cleaned
}
