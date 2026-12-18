use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Classroom, User};

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGradingSystem {
    #[validate(required, between(0, 100))]
    written_work: Option<i64>,
    #[validate(required, between(0, 100))]
    performance_task: Option<i64>,
    #[validate(required, between(0, 100))]
    quarterly_exam: Option<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut classroom: Classroom,
    Valid(input): Valid<UpdateGradingSystem>,
) -> laravel::Result<Redirect> {
    if classroom.user_id != user.id {
        return Err(laravel::abort(404));
    }

    let written_work = input.written_work.unwrap_or_default();
    let performance_task = input.performance_task.unwrap_or_default();
    let quarterly_exam = input.quarterly_exam.unwrap_or_default();

    if written_work + performance_task + quarterly_exam != 100 {
        invalid!("writtenWork" => "The grading weights must add up to 100%.");
    }

    update!(classroom {
        written_work_weight: written_work,
        performance_task_weight: performance_task,
        quarterly_exam_weight: quarterly_exam,
    })
    .await?;

    Ok(Redirect::back().with("status", "The grading system for this class was updated."))
}
