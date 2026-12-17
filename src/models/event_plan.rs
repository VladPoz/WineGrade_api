use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct EventPlan {
    pub id: i64,
    pub name: String,
    pub wine_count: i16,
    pub duration_minutes: i16,
    pub program: String,
    pub price: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(EventPlan)]
pub struct EventPlanFactory;

impl EventPlanFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EventPlan> {
        create!(EventPlan {
            name: fake.unique().word(),
            wine_count: 3_i16,
            duration_minutes: 60_i16,
            program: fake.sentence(),
            price: fake.decimal(1000..=5000, 2),
        })
    }

    pub fn free(self) -> Self {
        self.state(|plan, _| plan.price(Decimal::from(0)))
    }
}
