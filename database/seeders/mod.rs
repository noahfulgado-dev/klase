use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Classroom, Grade, Student, User};

const SCHOOL_YEAR: &str = "2025–2026";
const DEMO_EMAIL: &str = "demo@klase.test";

struct DemoClassroom {
    name: &'static str,
    section: &'static str,
    students: &'static [&'static str],
    pending_q2: usize,
}

const DEMO_CLASSROOMS: &[DemoClassroom] = &[
    DemoClassroom {
        name: "Mathematics 9",
        section: "Grade 9 · Rizal",
        students: &[
            "Maria Santos",
            "John Reyes",
            "Angela Cruz",
            "Mark Dela Peña",
            "Sofia Mendoza",
            "Liam Castillo",
            "Isabella Ramos",
            "Gabriel Flores",
            "Andrea Villanueva",
            "Miguel Bautista",
            "Patricia Gonzales",
            "Rafael Aquino",
        ],
        pending_q2: 1,
    },
    DemoClassroom {
        name: "Mathematics 9",
        section: "Grade 9 · Mabini",
        students: &[
            "Andrea Lim",
            "Carlos Mendoza",
            "Diana Reyes",
            "Ethan Villanueva",
            "Faith Domingo",
            "Hannah Castillo",
            "Ivan Navarro",
            "Julia Salvador",
            "Kevin Pascual",
        ],
        pending_q2: 2,
    },
    DemoClassroom {
        name: "Science 8",
        section: "Grade 8 · Bonifacio",
        students: &[
            "Alyssa Garcia",
            "Benjamin Cruz",
            "Chloe Ramos",
            "Daniel Flores",
            "Erika Santos",
            "Francisco Dela Cruz",
            "Grace Mendoza",
            "Henry Aquino",
        ],
        pending_q2: 2,
    },
    DemoClassroom {
        name: "Science 8",
        section: "Grade 8 · Aguinaldo",
        students: &[
            "Irene Bautista",
            "Jacob Villanueva",
            "Katherine Reyes",
            "Lorenzo Ramos",
            "Mia Gonzales",
            "Nathaniel Torres",
            "Olivia Castillo",
        ],
        pending_q2: 3,
    },
    DemoClassroom {
        name: "Mathematics 7",
        section: "Grade 7 · Luna",
        students: &[
            "Paolo Mendoza",
            "Queenie Santos",
            "Rafael Cruz",
            "Samantha Lim",
            "Theodore Flores",
            "Ursula Domingo",
        ],
        pending_q2: 4,
    },
];

/// Second-quarter scores for the first seeded section, matching the sample on the homepage.
const RIZAL_Q2: &[(i64, i64, i64)] = &[
    (92, 94, 90),
    (85, 89, 87),
    (96, 95, 95),
    (88, 86, 90),
    (90, 92, 89),
    (82, 85, 84),
    (88, 90, 86),
    (79, 82, 80),
    (91, 93, 90),
    (76, 80, 78),
    (87, 88, 85),
    (83, 81, 84),
];

#[derive(Clone, Copy)]
enum MissingComponent {
    WrittenWork,
    PerformanceTask,
    QuarterlyExam,
}

type Scores = (i64, i64, i64);

fn scores_for(class_index: usize, student_index: usize) -> (Scores, Scores) {
    if class_index == 0 {
        let (written, performance, exam) = RIZAL_Q2[student_index];
        let first_quarter = ((written - 2).max(75), (performance - 2).max(75), (exam - 1).max(75));

        return (first_quarter, (written, performance, exam));
    }

    let class = class_index as i64;
    let student = student_index as i64;
    let written = 83 + (student * 7 + class * 5 + 4) % 13;
    let performance = 84 + (student * 5 + class * 3 + 6) % 12;
    let exam = 82 + (student * 3 + class * 7 + 2) % 14;
    let lift = 1 + (student + class) % 3;

    (
        (written, performance, exam),
        (
            (written + lift).min(99),
            (performance + lift).min(99),
            (exam + lift - 1).min(99),
        ),
    )
}

fn missing_component(class_index: usize, offset_from_end: usize) -> MissingComponent {
    match (offset_from_end + usize::from(class_index == 0)) % 3 {
        0 => MissingComponent::WrittenWork,
        1 => MissingComponent::PerformanceTask,
        _ => MissingComponent::QuarterlyExam,
    }
}

async fn record_grade(
    student: &Student,
    quarter: i64,
    scores: Scores,
    missing: Option<MissingComponent>,
) -> laravel::Result<()> {
    let (mut written_work, mut performance_task, mut quarterly_exam) = (Some(scores.0), Some(scores.1), Some(scores.2));

    match missing {
        Some(MissingComponent::WrittenWork) => written_work = None,
        Some(MissingComponent::PerformanceTask) => performance_task = None,
        Some(MissingComponent::QuarterlyExam) => quarterly_exam = None,
        None => {}
    }

    create!(Grade {
        student,
        quarter,
        written_work,
        performance_task,
        quarterly_exam,
    })
    .await?;

    Ok(())
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::query().filter(User::email.eq(DEMO_EMAIL)).exists().await? {
        return Ok(());
    }

    let teacher = create!(User {
        name: "Rosa Torres",
        email: DEMO_EMAIL,
        email_verified_at: laravel::now(),
        password: "password",
    })
    .await?;

    for (class_index, demo) in DEMO_CLASSROOMS.iter().enumerate() {
        let classroom = create!(Classroom {
            user: &teacher,
            name: demo.name,
            section: demo.section,
            school_year: SCHOOL_YEAR,
        })
        .await?;

        let first_pending = demo.students.len() - demo.pending_q2;

        for (student_index, name) in demo.students.iter().enumerate() {
            let student = create!(Student {
                classroom: &classroom,
                name: *name,
            })
            .await?;

            let (first_quarter, second_quarter) = scores_for(class_index, student_index);

            record_grade(&student, 1, first_quarter, None).await?;

            let pending = if class_index == 0 {
                // John Reyes is still missing his performance task.
                (student_index == 1).then_some(MissingComponent::PerformanceTask)
            } else if student_index >= first_pending {
                Some(missing_component(class_index, demo.students.len() - 1 - student_index))
            } else {
                None
            };

            record_grade(&student, 2, second_quarter, pending).await?;
        }
    }

    Ok(())
}
