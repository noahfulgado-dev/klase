use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Classroom, Student};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingSystem {
    pub written_work: i64,
    pub performance_task: i64,
    pub quarterly_exam: i64,
}

impl GradingSystem {
    pub fn from_classroom(classroom: &Classroom) -> Self {
        Self {
            written_work: classroom.written_work_weight,
            performance_task: classroom.performance_task_weight,
            quarterly_exam: classroom.quarterly_exam_weight,
        }
    }
}

impl Default for GradingSystem {
    fn default() -> Self {
        Self {
            written_work: 30,
            performance_task: 50,
            quarterly_exam: 20,
        }
    }
}

#[model]
pub struct Grade {
    pub id: u64,
    pub student_id: u64,
    pub quarter: i64,
    pub written_work: Option<i64>,
    pub performance_task: Option<i64>,
    pub quarterly_exam: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub student: BelongsTo<Student>,
}

impl Grade {
    pub fn final_grade(&self, weights: GradingSystem) -> Option<i64> {
        let (Some(written_work), Some(performance_task), Some(quarterly_exam)) =
            (self.written_work, self.performance_task, self.quarterly_exam)
        else {
            return None;
        };

        Some(
            (written_work as f64 * weights.written_work as f64 / 100.0
                + performance_task as f64 * weights.performance_task as f64 / 100.0
                + quarterly_exam as f64 * weights.quarterly_exam as f64 / 100.0)
                .round() as i64,
        )
    }

    pub fn missing_count(&self) -> usize {
        [self.written_work, self.performance_task, self.quarterly_exam]
            .into_iter()
            .filter(Option::is_none)
            .count()
    }
}

pub fn descriptor(final_grade: i64) -> &'static str {
    match final_grade {
        90.. => "Outstanding",
        85..=89 => "Very satisfactory",
        80..=84 => "Satisfactory",
        75..=79 => "Fairly satisfactory",
        _ => "Did not meet expectations",
    }
}

#[factory(Grade)]
pub struct GradeFactory;

impl GradeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Grade> {
        create!(Grade {
            student: Student::factory(),
            quarter: 1,
            written_work: 88,
            performance_task: 90,
            quarterly_exam: 86,
        })
    }
}
