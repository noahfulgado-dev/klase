use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Classroom, Grade, GradingSystem, Student, User, descriptor};

#[laravel::query]
pub struct DashboardQuery {
    class: Option<u64>,
    #[default = 2]
    #[validate(between(1, 4))]
    quarter: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Stats {
    students: usize,
    classes: usize,
    pending: usize,
    average: Option<f64>,
    average_delta: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClassroomSummary {
    id: u64,
    name: String,
    section: String,
    school_year: String,
    students_count: usize,
    pending: usize,
    average: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GradeRow {
    id: u64,
    name: String,
    written_work: Option<i64>,
    performance_task: Option<i64>,
    quarterly_exam: Option<i64>,
    final_grade: Option<i64>,
    descriptor: Option<&'static str>,
    missing: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Encoding {
    quarter: i64,
    completed: usize,
    total: usize,
    percent: u32,
}

fn grade_for(student: &Student, quarter: i64) -> Option<&Grade> {
    student.grades.iter().find(|grade| grade.quarter == quarter)
}

/// Mean of the completed final grades, unrounded so differences stay accurate.
fn mean_grade(students: impl Iterator<Item = i64>) -> Option<f64> {
    let (sum, count) = students.fold((0_f64, 0_usize), |(sum, count), grade| (sum + grade as f64, count + 1));

    (count > 0).then(|| sum / count as f64)
}

fn round_one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn completed_finals<'a>(
    students: impl Iterator<Item = &'a Student> + 'a,
    quarter: i64,
    weights: GradingSystem,
) -> impl Iterator<Item = i64> + 'a {
    students.filter_map(move |student| grade_for(student, quarter).and_then(|grade| grade.final_grade(weights)))
}

fn pending_count(classroom: &Classroom, quarter: i64) -> usize {
    let weights = GradingSystem::from_classroom(classroom);

    classroom
        .students
        .iter()
        .filter(|student| {
            grade_for(student, quarter)
                .and_then(|grade| grade.final_grade(weights))
                .is_none()
        })
        .count()
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<Page> {
    let quarter = query.quarter;

    let classrooms = Classroom::query()
        .filter(Classroom::user_id.eq(user.id))
        .with(Classroom::students.with(Student::grades))
        .order_by(Classroom::id.asc())
        .get()
        .await?;

    let total_students: usize = classrooms.iter().map(|classroom| classroom.students.len()).sum();
    let pending: usize = classrooms
        .iter()
        .map(|classroom| pending_count(classroom, quarter))
        .sum();
    let completed = total_students - pending;

    let finals_for = |quarter: i64| -> Vec<i64> {
        classrooms
            .iter()
            .flat_map(|classroom| {
                let weights = GradingSystem::from_classroom(classroom);
                completed_finals(classroom.students.iter(), quarter, weights).collect::<Vec<_>>()
            })
            .collect()
    };

    let average = mean_grade(finals_for(quarter).into_iter());
    let previous_average = (quarter > 1)
        .then(|| mean_grade(finals_for(quarter - 1).into_iter()))
        .flatten();
    let average_delta = average
        .zip(previous_average)
        .map(|(current, previous)| current - previous);

    let stats = Stats {
        students: total_students,
        classes: classrooms.len(),
        pending,
        average: average.map(round_one_decimal),
        average_delta: average_delta.map(round_one_decimal),
    };

    let encoding = Encoding {
        quarter,
        completed,
        total: total_students,
        percent: if total_students == 0 {
            0
        } else {
            (completed as f64 / total_students as f64 * 100.0).round() as u32
        },
    };

    let summaries: Vec<ClassroomSummary> = classrooms
        .iter()
        .map(|classroom| {
            let weights = GradingSystem::from_classroom(classroom);

            ClassroomSummary {
                id: classroom.id,
                name: classroom.name.clone(),
                section: classroom.section.clone(),
                school_year: classroom.school_year.clone(),
                students_count: classroom.students.len(),
                pending: pending_count(classroom, quarter),
                average: mean_grade(completed_finals(classroom.students.iter(), quarter, weights))
                    .map(round_one_decimal),
            }
        })
        .collect();

    let selected = query
        .class
        .and_then(|id| classrooms.iter().find(|classroom| classroom.id == id))
        .or_else(|| classrooms.first());

    let grading_system = selected.map(GradingSystem::from_classroom).unwrap_or_default();

    let selected_class = selected.and_then(|classroom| {
        summaries
            .iter()
            .find(|summary| summary.id == classroom.id)
            .map(|summary| ClassroomSummary {
                id: summary.id,
                name: summary.name.clone(),
                section: summary.section.clone(),
                school_year: summary.school_year.clone(),
                students_count: summary.students_count,
                pending: summary.pending,
                average: summary.average,
            })
    });

    let gradebook: Vec<GradeRow> = selected
        .map(|classroom| {
            let weights = GradingSystem::from_classroom(classroom);
            let mut students: Vec<&Student> = classroom.students.iter().collect();
            students.sort_by_key(|student| student.id);

            students
                .into_iter()
                .map(|student| {
                    let grade = grade_for(student, quarter);
                    let final_grade = grade.and_then(|grade| grade.final_grade(weights));

                    GradeRow {
                        id: student.id,
                        name: student.name.clone(),
                        written_work: grade.and_then(|grade| grade.written_work),
                        performance_task: grade.and_then(|grade| grade.performance_task),
                        quarterly_exam: grade.and_then(|grade| grade.quarterly_exam),
                        final_grade,
                        descriptor: final_grade.map(descriptor),
                        missing: grade.map_or(3, Grade::missing_count),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats,
            classrooms => summaries,
            selectedClass => selected_class,
            quarter,
            gradingSystem => grading_system,
            gradebook,
            encoding,
        },
    ))
}
