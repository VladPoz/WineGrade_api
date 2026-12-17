use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Booking;

#[model]
pub struct PromoCode {
    pub id: i64,
    pub booking_id: i64,
    pub code: String,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
}

impl PromoCode {
    pub fn is_used(&self) -> bool {
        self.used_at.is_some()
    }
}
