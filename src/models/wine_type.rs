use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct WineType {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(WineType)]
pub struct WineTypeFactory;

impl WineTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WineType> {
        create!(WineType {
            name: fake.unique().word(),
        })
    }
}
