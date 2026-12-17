use laravel::prelude::*;

use crate::http::api::{self, Page};
use crate::http::resources::BookingResource;
use crate::models::{Booking, Event, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page<BookingResource>> {
    let bookings = Booking::query()
        .with((Booking::event.with(Event::plan), Booking::promo_code, Booking::payments))
        .filter(Booking::user_id.eq(user.id))
        .order_by(Booking::created_at.desc())
        .order_by(Booking::id.desc())
        .paginate(15)
        .await?;

    Ok(api::page(
        bookings.map(|booking| BookingResource::from(&booking)),
        "Request completed successfully.",
    ))
}
