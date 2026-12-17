use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::http::resources::Statistics;
use crate::models::{BookingStatus, Event, User};

/// A user's attended events, distinct reviewed wines, and average overall score.
pub async fn for_user(user: &User) -> laravel::Result<Statistics> {
    let id = user.id;
    let attended = BookingStatus::Attended;

    let attended_events = db::query!("SELECT COUNT(*) FROM bookings WHERE user_id = {id} AND status = {attended}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let reviews = db::query!(
        "SELECT COUNT(DISTINCT wine_id) AS wines, AVG(overall_score)::float8 AS average
         FROM tasting_reviews WHERE user_id = {id}"
    )
    .select_one_as::<ReviewTotals>()
    .await?;

    let (reviewed_wines, average_score) = reviews.map_or((0, None), |totals| (totals.wines, totals.average));

    Ok(Statistics {
        attended_events: attended_events as u64,
        reviewed_wines: reviewed_wines as u64,
        average_score: average_score.map(|score| (score * 100.0).round() / 100.0),
    })
}

#[derive(db::FromRow)]
struct ReviewTotals {
    wines: i64,
    average: Option<f64>,
}

/// An administrator's overview of an event: places, bookings by status, demo revenue, and ratings.
#[derive(Serialize)]
pub struct EventStatistics {
    pub event_id: i64,
    pub capacity: i32,
    pub available_places: i32,
    pub booked_places: i32,
    pub bookings: BookingCounts,
    pub simulated_revenue: Decimal,
    pub failed_payments: i64,
    pub reviews_count: i64,
    pub average_score: Option<f64>,
    pub wines: Vec<WineScore>,
}

#[derive(Default, Serialize)]
pub struct BookingCounts {
    pub pending: i64,
    pub confirmed: i64,
    pub cancelled: i64,
    pub attended: i64,
}

#[derive(Serialize, db::FromRow)]
pub struct WineScore {
    pub wine_id: i64,
    pub name: String,
    pub reviews_count: i64,
    pub average_score: Option<f64>,
    pub average_taste: Option<f64>,
    pub average_aroma: Option<f64>,
    pub average_color: Option<f64>,
}

#[derive(db::FromRow)]
struct StatusCount {
    status: BookingStatus,
    total: i64,
}

pub async fn for_event(event: &Event) -> laravel::Result<EventStatistics> {
    let id = event.id;

    let mut bookings = BookingCounts::default();
    let counts = db::query!("SELECT status, COUNT(*) AS total FROM bookings WHERE event_id = {id} GROUP BY status")
        .select_as::<StatusCount>()
        .await?;

    for count in counts {
        match count.status {
            BookingStatus::Pending => bookings.pending = count.total,
            BookingStatus::Confirmed => bookings.confirmed = count.total,
            BookingStatus::Cancelled => bookings.cancelled = count.total,
            BookingStatus::Attended => bookings.attended = count.total,
        }
    }

    let revenue = db::query!(
        "SELECT COALESCE(SUM(payments.amount), 0) FROM payments
         JOIN bookings ON bookings.id = payments.booking_id
         WHERE bookings.event_id = {id} AND bookings.status <> 'cancelled' AND payments.status = 'simulated'"
    )
    .scalar::<Decimal>()
    .await?
    .unwrap_or_default();

    let failed_payments = db::query!(
        "SELECT COUNT(*) FROM payments JOIN bookings ON bookings.id = payments.booking_id
         WHERE bookings.event_id = {id} AND payments.status = 'failed'"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let wines = db::query!(
        "SELECT wines.id AS wine_id, wines.name,
                COUNT(tasting_reviews.id) AS reviews_count,
                ROUND(AVG(tasting_reviews.overall_score), 2)::float8 AS average_score,
                ROUND(AVG(tasting_reviews.taste), 2)::float8 AS average_taste,
                ROUND(AVG(tasting_reviews.aroma), 2)::float8 AS average_aroma,
                ROUND(AVG(tasting_reviews.color), 2)::float8 AS average_color
         FROM event_wines
         JOIN wines ON wines.id = event_wines.wine_id
         LEFT JOIN tasting_reviews ON tasting_reviews.wine_id = wines.id AND tasting_reviews.event_id = event_wines.event_id
         WHERE event_wines.event_id = {id}
         GROUP BY wines.id, wines.name, event_wines.position
         ORDER BY event_wines.position, wines.id"
    )
    .select_as::<WineScore>()
    .await?;

    let reviews_count = wines.iter().map(|wine| wine.reviews_count).sum();

    let average_score =
        db::query!("SELECT ROUND(AVG(overall_score), 2)::float8 FROM tasting_reviews WHERE event_id = {id}")
            .scalar::<Option<f64>>()
            .await?
            .flatten();

    Ok(EventStatistics {
        event_id: event.id,
        capacity: event.capacity,
        available_places: event.available_places,
        booked_places: event.capacity - event.available_places,
        bookings,
        simulated_revenue: revenue,
        failed_payments,
        reviews_count,
        average_score,
        wines,
    })
}
