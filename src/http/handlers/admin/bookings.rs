use laravel::prelude::*;

use crate::http::api::{self, Page};
use crate::http::resources::BookingResource;
use crate::models::{Booking, BookingStatus, Event};

#[laravel::query]
pub struct BookingFilters {
    pub event_id: Option<i64>,
    pub status: Option<BookingStatus>,
    #[default = 20]
    #[validate(between(1, 100))]
    pub per_page: u64,
}

/// Every booking with its participant, event, promo code, and demo payments.
pub async fn index(Query(filters): Query<BookingFilters>) -> laravel::Result<Page<BookingResource>> {
    let bookings = Booking::query()
        .with((
            Booking::user,
            Booking::event.with(Event::plan),
            Booking::promo_code,
            Booking::payments,
        ))
        .when_some(filters.event_id, |query, id| query.filter(Booking::event_id.eq(id)))
        .when_some(filters.status, |query, status| query.filter(Booking::status.eq(status)))
        .order_by(Booking::created_at.desc())
        .order_by(Booking::id.desc())
        .paginate(filters.per_page)
        .await?;

    Ok(api::page(
        bookings.map(|booking| BookingResource::from(&booking)),
        "Request completed successfully.",
    ))
}
