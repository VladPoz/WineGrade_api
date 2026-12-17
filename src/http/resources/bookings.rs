use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use super::{DEMO_PAYMENT_NOTICE, EventResource, UserResource};
use crate::models::{Booking, BookingStatus, Payment, PaymentStatus, UserCard};

#[derive(Serialize)]
pub struct BookingResource {
    pub id: i64,
    pub status: BookingStatus,
    pub amount: Decimal,
    pub promo_code: Option<String>,
    pub confirmed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub attended_at: Option<Timestamp>,
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<EventResource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant: Option<UserResource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payments: Option<Vec<PaymentResource>>,
}

impl BookingResource {
    /// Includes the event, participant, and payments only when the booking has them loaded.
    pub fn from(booking: &Booking) -> Self {
        Self {
            id: booking.id,
            status: booking.status,
            amount: booking.amount.clone(),
            promo_code: booking
                .promo_code
                .try_loaded()
                .and_then(|code| code.as_ref())
                .map(|code| code.code.clone()),
            confirmed_at: booking.confirmed_at,
            cancelled_at: booking.cancelled_at,
            attended_at: booking.attended_at,
            created_at: booking.created_at,
            event: booking.event.try_loaded().map(EventResource::from),
            participant: booking.user.try_loaded().map(UserResource::from),
            payments: booking
                .payments
                .try_loaded()
                .map(|payments| payments.iter().map(PaymentResource::from).collect()),
        }
    }
}

#[derive(Serialize)]
pub struct PaymentResource {
    pub id: i64,
    pub booking_id: i64,
    pub amount: Decimal,
    pub currency: String,
    pub status: PaymentStatus,
    pub is_real_transaction: bool,
    pub notice: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<CardResource>,
    pub created_at: Timestamp,
}

impl From<&Payment> for PaymentResource {
    fn from(payment: &Payment) -> Self {
        Self {
            id: payment.id,
            booking_id: payment.booking_id,
            amount: payment.amount.clone(),
            currency: payment.currency.clone(),
            status: payment.status,
            is_real_transaction: false,
            notice: DEMO_PAYMENT_NOTICE,
            card: payment
                .user_card
                .try_loaded()
                .and_then(|card| card.as_ref())
                .map(CardResource::from),
            created_at: payment.created_at,
        }
    }
}

/// A demo card: only its brand and last four digits are ever stored or returned.
#[derive(Serialize)]
pub struct CardResource {
    pub id: i64,
    pub holder_name: String,
    pub brand: String,
    pub last_four: String,
    pub masked_number: String,
    pub exp_month: i16,
    pub exp_year: i16,
    pub is_test_card: bool,
    pub notice: &'static str,
}

impl From<&UserCard> for CardResource {
    fn from(card: &UserCard) -> Self {
        Self {
            id: card.id,
            holder_name: card.holder_name.clone(),
            brand: card.brand.clone(),
            last_four: card.last_four.clone(),
            masked_number: format!("•••• •••• •••• {}", card.last_four),
            exp_month: card.exp_month,
            exp_year: card.exp_year,
            is_test_card: true,
            notice: DEMO_PAYMENT_NOTICE,
        }
    }
}

/// The result of checking a promo code at the door.
#[derive(Serialize)]
pub struct PromoCodeCheck {
    pub code: String,
    pub valid: bool,
    pub reason: Option<&'static str>,
    pub used_at: Option<Timestamp>,
    pub booking: BookingResource,
}
