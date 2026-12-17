use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str;
use laravel::validation::invalid;

use crate::models::{
    Booking, BookingStatus, CardScenario, Event, EventPlan, EventStatus, Payment, PaymentStatus, PromoCode, User,
    UserCard,
};

/// How a booking attempt ended once its simulated payment ran.
pub enum Outcome {
    Confirmed(Booking),
    PaymentDeclined(Booking),
}

/// Books a place for the user: checks the event, simulates the payment, issues a promo code,
/// and confirms the booking, all in one transaction that holds the event's row lock.
pub async fn book(user: &User, event_id: i64, card: Option<&UserCard>) -> laravel::Result<Outcome> {
    let outcome = db::transaction(async |_| {
        let mut event = Event::query()
            .filter(Event::id.eq(event_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        ensure_bookable(&event)?;

        let already_booked = Booking::query()
            .filter(Booking::user_id.eq(user.id) & Booking::event_id.eq(event.id))
            .filter(Booking::status.is_in(BookingStatus::ACTIVE))
            .exists()
            .await?;

        if already_booked {
            laravel::abort!(409, "You already have an active booking for this event.");
        }

        let price = EventPlan::find_or_fail(event.plan_id).await?.price;

        if price > Decimal::from(0) && card.is_none() {
            invalid!(card_id => "A demo card is required to book a paid event.");
        }

        let mut booking = create!(Booking {
            user: user,
            event: &event,
            amount: &price,
        })
        .await?;

        let payment = simulate_payment(&booking, card).await?;

        if payment.status == PaymentStatus::Failed {
            update!(booking {
                status: BookingStatus::Cancelled,
                cancelled_at: laravel::now(),
            })
            .await?;

            return Ok(Outcome::PaymentDeclined(booking));
        }

        update!(event { available_places -= 1 }).await?;

        create!(PromoCode {
            booking: &booking,
            code: new_promo_code(),
        })
        .await?;

        update!(booking {
            status: BookingStatus::Confirmed,
            confirmed_at: laravel::now(),
        })
        .await?;

        Ok(Outcome::Confirmed(booking))
    })
    .await;

    match outcome {
        Err(error) if db::is_unique_violation(&error) => {
            laravel::abort!(409, "You already have an active booking for this event.")
        }
        outcome => outcome,
    }
}

/// Cancels a booking and gives its place back to the event.
pub async fn cancel(booking: &Booking) -> laravel::Result<Booking> {
    db::transaction(async |_| {
        let mut booking = Booking::query()
            .filter(Booking::id.eq(booking.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if !booking.is_cancellable() {
            laravel::abort!(409, "Only pending or confirmed bookings can be cancelled.");
        }

        let mut event = Event::query()
            .filter(Event::id.eq(booking.event_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if event.status == EventStatus::Completed {
            laravel::abort!(409, "Bookings for a completed event can't be cancelled.");
        }

        if booking.status == BookingStatus::Confirmed && event.status != EventStatus::Cancelled {
            update!(event { available_places += 1 }).await?;
        }

        update!(booking {
            status: BookingStatus::Cancelled,
            cancelled_at: laravel::now(),
        })
        .await?;

        Ok(booking)
    })
    .await
}

fn ensure_bookable(event: &Event) -> laravel::Result<()> {
    match event.status {
        EventStatus::Published => {}
        EventStatus::Draft => laravel::abort!(404, "The event isn't open for booking."),
        EventStatus::Completed => laravel::abort!(409, "The event has already taken place."),
        EventStatus::Cancelled => laravel::abort!(409, "The event has been cancelled."),
    }

    if event.available_places <= 0 {
        laravel::abort!(409, "There are no places left for this event.");
    }

    Ok(())
}

/// Records a demo payment. No payment gateway is ever contacted: the outcome comes from the card's
/// test scenario, and a free event is simulated without a card.
async fn simulate_payment(booking: &Booking, card: Option<&UserCard>) -> laravel::Result<Payment> {
    let status = match card {
        Some(card) if card.scenario == CardScenario::Decline => PaymentStatus::Failed,
        _ => PaymentStatus::Simulated,
    };

    create!(Payment {
        booking: booking,
        user_id: booking.user_id,
        user_card_id: card.map(|card| card.id),
        amount: &booking.amount,
        status: status,
    })
    .await
}

fn new_promo_code() -> String {
    format!("VG-{}", str::random(10).to_uppercase())
}
