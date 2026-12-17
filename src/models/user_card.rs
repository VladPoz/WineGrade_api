use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// How a demo card answers a simulated payment, decided by which test number it was added with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CardScenario {
    Approve,
    Decline,
}

#[model]
pub struct UserCard {
    pub id: i64,
    pub user_id: i64,
    pub holder_name: String,
    pub brand: String,
    pub last_four: String,
    pub exp_month: i16,
    pub exp_year: i16,
    #[default]
    pub scenario: CardScenario,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(UserCard)]
pub struct UserCardFactory;

impl UserCardFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<UserCard> {
        create!(UserCard {
            user: User::factory(),
            holder_name: fake.name(),
            brand: "visa",
            last_four: "4242",
            exp_month: 12_i16,
            exp_year: 2030_i16,
        })
    }

    pub fn declining(self) -> Self {
        self.state(|card, _| card.scenario(CardScenario::Decline).last_four("0002"))
    }
}
