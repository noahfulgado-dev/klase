use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Student, User};

#[model]
pub struct Classroom {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub section: String,
    pub school_year: String,
    #[default]
    pub written_work_weight: i64,
    #[default]
    pub performance_task_weight: i64,
    #[default]
    pub quarterly_exam_weight: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub students: HasMany<Student>,
}

#[factory(Classroom)]
pub struct ClassroomFactory;

impl ClassroomFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Classroom> {
        create!(Classroom {
            user: User::factory(),
            name: fake.word(),
            section: "Grade 9 · Rizal",
            school_year: "2025–2026",
        })
    }
}
