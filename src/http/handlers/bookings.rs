pub mod cancellations;

use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::bookings::{self, Outcome};
use crate::http::api::{self, Success};
use crate::http::resources::{BookingResource, DEMO_PAYMENT_NOTICE};
use crate::models::{Booking, Event, Payment, User, UserCard};

#[laravel::input]
#[validate(authenticated)]
pub struct NewBooking {
    #[validate(required)]
    pub event_id: i64,
    pub card_id: Option<i64>,
}

#[derive(Serialize)]
pub struct BookingReceipt {
    #[serde(flatten)]
    pub booking: BookingResource,
    pub payment_notice: &'static str,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewBooking>,
) -> laravel::Result<Response> {
    let card = match form.card_id {
        Some(id) => {
            let card = UserCard::query()
                .filter(UserCard::id.eq(id) & UserCard::user_id.eq(user.id))
                .first()
                .await?;

            let Some(card) = card else {
                invalid!(card_id => "The selected card is invalid.");
            };

            Some(card)
        }
        None => None,
    };

    match bookings::book(&user, form.event_id, card.as_ref()).await? {
        Outcome::Confirmed(booking) => {
            let receipt = receipt(booking.id).await?;
            Ok(api::created(
                receipt,
                "The booking is confirmed. The payment was simulated in demo mode.",
            )
            .into_response())
        }
        Outcome::PaymentDeclined(booking) => {
            let receipt = receipt(booking.id).await?;
            Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({
                    "success": false,
                    "message": "The demo payment was declined, so the booking was cancelled.",
                    "errors": { "card_id": ["The demo card declined the simulated payment."] },
                    "data": receipt,
                })),
            )
                .into_response())
        }
    }
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    booking: Booking,
) -> laravel::Result<Success<BookingReceipt>> {
    if booking.user_id != user.id && !user.is_admin() {
        laravel::abort!(404);
    }

    Ok(api::ok(receipt(booking.id).await?, "Request completed successfully."))
}

pub(crate) async fn receipt(id: i64) -> laravel::Result<BookingReceipt> {
    let booking = Booking::query()
        .with((
            Booking::event.with(Event::plan),
            Booking::promo_code,
            Booking::payments.with(Payment::user_card),
        ))
        .find_or_fail(id)
        .await?;

    Ok(BookingReceipt {
        booking: BookingResource::from(&booking),
        payment_notice: DEMO_PAYMENT_NOTICE,
    })
}
