use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct GrapeVariety {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(GrapeVariety)]
pub struct GrapeVarietyFactory;

impl GrapeVarietyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<GrapeVariety> {
        create!(GrapeVariety {
            name: fake.unique().word(),
        })
    }
}
