use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use laravel::time::civil::Time;

use crate::models::Event;

#[model]
pub struct EventSchedule {
    pub id: i64,
    pub event_id: i64,
    pub starts_at: Time,
    pub title: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
}
