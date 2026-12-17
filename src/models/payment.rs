use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, User, UserCard};

/// Payments are never real transactions: they are either simulated successfully or failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Simulated,
    Failed,
}

#[model]
pub struct Payment {
    pub id: i64,
    pub booking_id: i64,
    pub user_id: i64,
    pub user_card_id: Option<i64>,
    pub amount: Decimal,
    #[default]
    pub currency: String,
    pub status: PaymentStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub user_card: BelongsTo<Option<UserCard>>,
}
