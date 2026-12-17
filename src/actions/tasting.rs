use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::config::vinograde::VinoGrade;
use crate::models::{Booking, BookingStatus, Event, EventStatus, EventWine, TastingReview, User, Wine, WineQrCode};

/// What a participant may review after scanning a wine's QR code, and until when.
pub struct ReviewAccess {
    pub event: Event,
    pub wine: Wine,
    pub closes_at: Timestamp,
}

/// Runs every check that guards the review form, in the order the participant would hit them.
pub async fn authorize(user: &User, code: &WineQrCode) -> laravel::Result<ReviewAccess> {
    let event = Event::query().with(Event::plan).find_or_fail(code.event_id).await?;

    let on_program = EventWine::query()
        .filter(EventWine::event_id.eq(event.id) & EventWine::wine_id.eq(code.wine_id))
        .exists()
        .await?;

    if !on_program {
        laravel::abort!(404, "This QR code doesn't belong to the event's program.");
    }

    if event.status != EventStatus::Completed {
        laravel::abort!(403, "Wines can be reviewed once the event is completed.");
    }

    let attended = Booking::query()
        .filter(Booking::user_id.eq(user.id) & Booking::event_id.eq(event.id))
        .filter(Booking::status.eq(BookingStatus::Attended))
        .exists()
        .await?;

    if !attended {
        laravel::abort!(
            403,
            "Only participants whose attendance was confirmed may review this wine."
        );
    }

    if has_reviewed(user, &event, code.wine_id).await? {
        laravel::abort!(409, "You have already reviewed this wine at this event.");
    }

    let window = VinoGrade::current().review_window_hours;
    let closes_at = event.reviews_close_at(window).or_abort(403)?;

    if laravel::now().timestamp() > closes_at {
        laravel::abort!(403, "The review period for this event has ended.");
    }

    let wine = Wine::query()
        .scope(Wine::with_details)
        .find_or_fail(code.wine_id)
        .await?;

    Ok(ReviewAccess { event, wine, closes_at })
}

/// The criteria a participant scored, each from 1 to 5.
pub struct Scores {
    pub taste: i16,
    pub aroma: i16,
    pub color: i16,
    pub comment: Option<String>,
}

pub async fn submit(user: &User, access: &ReviewAccess, scores: Scores) -> laravel::Result<TastingReview> {
    let review = create!(TastingReview {
        user: user,
        event: &access.event,
        wine: &access.wine,
        taste: scores.taste,
        aroma: scores.aroma,
        color: scores.color,
        overall_score: TastingReview::overall(scores.taste, scores.aroma, scores.color),
        comment: scores.comment,
    })
    .await;

    match review {
        Err(error) if db::is_unique_violation(&error) => {
            laravel::abort!(409, "You have already reviewed this wine at this event.")
        }
        review => review,
    }
}

async fn has_reviewed(user: &User, event: &Event, wine_id: i64) -> laravel::Result<bool> {
    TastingReview::query()
        .filter(TastingReview::user_id.eq(user.id))
        .filter(TastingReview::event_id.eq(event.id) & TastingReview::wine_id.eq(wine_id))
        .exists()
        .await
}
