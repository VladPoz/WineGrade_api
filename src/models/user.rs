use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Favorite, UserCard};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Admin,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[default]
    pub role: Role,
    pub login: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub favorites: HasMany<Favorite>,
    #[has_many]
    pub bookings: HasMany<Booking>,
    #[has_many]
    pub cards: HasMany<UserCard>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            login: fake.unique().user_name(),
            email: fake.unique().email(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }
}
