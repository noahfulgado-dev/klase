use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Classroom, Grade};

#[model]
pub struct Student {
    pub id: u64,
    pub classroom_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub classroom: BelongsTo<Classroom>,
    #[has_many]
    pub grades: HasMany<Grade>,
}

#[factory(Student)]
pub struct StudentFactory;

impl StudentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Student> {
        create!(Student {
            classroom: Classroom::factory(),
            name: fake.name(),
        })
    }
}
