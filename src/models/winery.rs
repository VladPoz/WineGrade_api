use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Winery {
    pub id: i64,
    pub name: String,
    pub country: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Winery)]
pub struct WineryFactory;

impl WineryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Winery> {
        create!(Winery {
            name: fake.unique().company(),
            country: fake.country(),
        })
    }
}
