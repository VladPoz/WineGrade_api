use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, EventPlan, EventQrCode, EventSchedule, EventWine, WineQrCode};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Draft,
    Published,
    Completed,
    Cancelled,
}

#[model]
pub struct Event {
    pub id: i64,
    pub plan_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub location: String,
    pub address: String,
    pub event_date: Date,
    pub start_time: Time,
    pub end_time: Time,
    pub duration: i16,
    pub capacity: i32,
    pub available_places: i32,
    #[default]
    pub status: EventStatus,
    pub published_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub plan: BelongsTo<EventPlan>,
    #[has_many]
    pub event_wines: HasMany<EventWine>,
    #[has_many]
    pub schedules: HasMany<EventSchedule>,
    #[has_many]
    pub bookings: HasMany<Booking>,
    #[has_one]
    pub qr_code: HasOne<Option<EventQrCode>>,
    #[has_many]
    pub wine_qr_codes: HasMany<WineQrCode>,
}

impl Event {
    /// Events that guests may see: everything except drafts.
    pub fn is_public(&self) -> bool {
        self.status != EventStatus::Draft
    }

    /// The moment the review window closes, once the event has been completed.
    pub fn reviews_close_at(&self, window_hours: i64) -> Option<Timestamp> {
        self.completed_at
            .map(|completed_at| completed_at + window_hours.hours())
    }
}

#[factory(Event)]
pub struct EventFactory;

impl EventFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Event> {
        create!(Event {
            plan: EventPlan::factory(),
            name: fake.sentence(),
            description: fake.paragraph(),
            location: fake.company(),
            address: fake.street_address(),
            event_date: fake.future_date(30.days()),
            start_time: Time::constant(18, 0, 0, 0),
            end_time: Time::constant(19, 30, 0, 0),
            duration: 90_i16,
            capacity: 20,
            available_places: 20,
        })
    }

    pub fn published(self) -> Self {
        self.state(|event, _| event.status(EventStatus::Published).published_at(laravel::now()))
    }

    pub fn completed(self) -> Self {
        self.state(|event, _| {
            event
                .status(EventStatus::Completed)
                .published_at(laravel::now())
                .completed_at(laravel::now())
        })
    }

    pub fn cancelled(self) -> Self {
        self.state(|event, _| event.status(EventStatus::Cancelled).cancelled_at(laravel::now()))
    }

    pub fn with_places(self, places: i32) -> Self {
        self.state(move |event, _| event.capacity(places.max(1)).available_places(places))
    }
}
