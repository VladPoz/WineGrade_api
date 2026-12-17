use laravel::prelude::*;

use crate::actions::attendance;
use crate::http::api::{self, Success};
use crate::http::handlers::bookings::{self, BookingReceipt};
use crate::models::Booking;

#[laravel::input]
#[validate(authenticated)]
pub struct AttendanceConfirmation {
    #[validate(required, max_length(32))]
    pub code: String,
}

pub async fn store(
    booking: Booking,
    Valid(form): Valid<AttendanceConfirmation>,
) -> laravel::Result<Success<BookingReceipt>> {
    let booking = attendance::confirm(&booking, &form.code).await?;

    Ok(api::ok(
        bookings::receipt(booking.id).await?,
        "Attendance confirmed. The promo code can no longer be used.",
    ))
}
