use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Classroom, Grade, Student, User};

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGrade {
    #[validate(required, between(1, 4))]
    quarter: i64,
    #[validate(between(0, 100))]
    written_work: Option<i64>,
    #[validate(between(0, 100))]
    performance_task: Option<i64>,
    #[validate(between(0, 100))]
    quarterly_exam: Option<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    classroom: Classroom,
    student: Student,
    Valid(input): Valid<UpdateGrade>,
) -> laravel::Result<Redirect> {
    if classroom.user_id != user.id || student.classroom_id != classroom.id {
        return Err(laravel::abort(404));
    }

    let existing = Grade::query()
        .filter(Grade::student_id.eq(student.id))
        .filter(Grade::quarter.eq(input.quarter))
        .first()
        .await?;

    match existing {
        Some(mut grade) => {
            update!(grade {
                written_work: input.written_work,
                performance_task: input.performance_task,
                quarterly_exam: input.quarterly_exam,
            })
            .await?;
        }
        None => {
            create!(Grade {
                student: &student,
                quarter: input.quarter,
                written_work: input.written_work,
                performance_task: input.performance_task,
                quarterly_exam: input.quarterly_exam,
            })
            .await?;
        }
    }

    Ok(Redirect::back().with(
        "status",
        format!("{}'s Q{} scores were saved.", student.name, input.quarter),
    ))
}
