use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::resources::{BookingResource, PromoCodeCheck};
use crate::models::{Booking, BookingStatus, Event, EventStatus, PromoCode};

/// Looks a promo code up at the door and explains whether it admits its holder.
pub async fn check(code: &str) -> laravel::Result<PromoCodeCheck> {
    let promo = PromoCode::query()
        .filter(PromoCode::code.eq(code.trim().to_uppercase()))
        .first()
        .await?
        .or_abort(404)?;

    let booking = Booking::query()
        .with((Booking::user, Booking::event.with(Event::plan), Booking::promo_code))
        .find_or_fail(promo.booking_id)
        .await?;

    let reason = refusal(&booking, &booking.event, &promo);

    Ok(PromoCodeCheck {
        code: promo.code.clone(),
        valid: reason.is_none(),
        reason,
        used_at: promo.used_at,
        booking: BookingResource::from(&booking),
    })
}

/// Confirms that the booking's holder came, using up the promo code they presented.
pub async fn confirm(booking: &Booking, code: &str) -> laravel::Result<Booking> {
    db::transaction(async |_| {
        let mut booking = Booking::query()
            .filter(Booking::id.eq(booking.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        let Some(mut promo) = PromoCode::first_where(PromoCode::booking_id.eq(booking.id)).await? else {
            laravel::abort!(409, "The booking has no promo code.");
        };

        if promo.code != code.trim().to_uppercase() {
            invalid!(code => "The promo code doesn't belong to this booking.");
        }

        let event = Event::find_or_fail(booking.event_id).await?;

        if let Some(reason) = refusal(&booking, &event, &promo) {
            laravel::abort!(409, "{reason}");
        }

        update!(booking {
            status: BookingStatus::Attended,
            attended_at: laravel::now(),
        })
        .await?;

        update!(promo {
            used_at: laravel::now()
        })
        .await?;

        Ok(booking)
    })
    .await
}

fn refusal(booking: &Booking, event: &Event, promo: &PromoCode) -> Option<&'static str> {
    if promo.is_used() || booking.status == BookingStatus::Attended {
        return Some("The promo code has already been used.");
    }

    if booking.status != BookingStatus::Confirmed {
        return Some("The booking isn't confirmed.");
    }

    match event.status {
        EventStatus::Published | EventStatus::Completed => None,
        EventStatus::Cancelled => Some("The event has been cancelled."),
        EventStatus::Draft => Some("The event hasn't been published."),
    }
}
