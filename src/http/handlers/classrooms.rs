use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Classroom, User};

#[laravel::input(fills = Classroom)]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct NewClassroom {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255))]
    section: String,
    #[validate(required, max_length(50))]
    school_year: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewClassroom>,
) -> laravel::Result<Redirect> {
    let classroom = create!(Classroom {
        user: &user,
        name: input.name.trim(),
        section: input.section.trim(),
        school_year: input.school_year.trim(),
    })
    .await?;

    Ok(Redirect::to(format!("/dashboard?class={}", classroom.id))
        .with("status", format!("{} was added to your classes.", classroom.name)))
}
