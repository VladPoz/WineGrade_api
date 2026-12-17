use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Event, Payment, PromoCode, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BookingStatus {
    Pending,
    Confirmed,
    Cancelled,
    Attended,
}

impl BookingStatus {
    pub const ACTIVE: [BookingStatus; 3] = [Self::Pending, Self::Confirmed, Self::Attended];
}

#[model]
pub struct Booking {
    pub id: i64,
    pub user_id: i64,
    pub event_id: i64,
    #[default]
    pub status: BookingStatus,
    pub amount: Decimal,
    pub confirmed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub attended_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub event: BelongsTo<Event>,
    #[has_one]
    pub promo_code: HasOne<Option<PromoCode>>,
    #[has_many]
    pub payments: HasMany<Payment>,
}

impl Booking {
    pub fn is_cancellable(&self) -> bool {
        matches!(self.status, BookingStatus::Pending | BookingStatus::Confirmed)
    }
}

#[factory(Booking)]
pub struct BookingFactory;

impl BookingFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Booking> {
        create!(Booking {
            user: User::factory(),
            event: Event::factory(),
            amount: Decimal::from(15000),
        })
    }

    pub fn confirmed(self) -> Self {
        self.state(|booking, _| booking.status(BookingStatus::Confirmed).confirmed_at(laravel::now()))
    }

    pub fn attended(self) -> Self {
        self.state(|booking, _| {
            booking
                .status(BookingStatus::Attended)
                .confirmed_at(laravel::now())
                .attended_at(laravel::now())
        })
    }
}
