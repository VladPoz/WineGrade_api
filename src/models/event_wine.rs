use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Event, Wine};

#[model]
pub struct EventWine {
    pub id: i64,
    pub event_id: i64,
    pub wine_id: i64,
    #[default]
    pub position: i16,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
    #[belongs_to]
    pub wine: BelongsTo<Wine>,
}
