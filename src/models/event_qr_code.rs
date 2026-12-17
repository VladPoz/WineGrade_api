use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Event;

#[model]
pub struct EventQrCode {
    pub id: i64,
    pub event_id: i64,
    pub token: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
}
