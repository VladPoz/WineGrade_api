use laravel::prelude::*;

use super::BookingReceipt;
use crate::actions::bookings;
use crate::http::api::{self, Success};
use crate::models::{Booking, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    booking: Booking,
) -> laravel::Result<Success<BookingReceipt>> {
    if booking.user_id != user.id {
        laravel::abort!(404);
    }

    let booking = bookings::cancel(&booking).await?;

    Ok(api::ok(
        super::receipt(booking.id).await?,
        "The booking was cancelled and its place released.",
    ))
}
