use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Classroom, Student, User};

#[laravel::input(fills = Student)]
#[validate(authenticated)]
pub struct NewStudent {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    classroom: Classroom,
    Valid(input): Valid<NewStudent>,
) -> laravel::Result<Redirect> {
    if classroom.user_id != user.id {
        return Err(laravel::abort(404));
    }

    let student = create!(Student {
        classroom: &classroom,
        name: input.name.trim(),
    })
    .await?;

    Ok(Redirect::back().with("status", format!("{} was added to the class masterlist.", student.name)))
}
