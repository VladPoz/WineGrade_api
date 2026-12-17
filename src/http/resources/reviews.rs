use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::TastingReview;

#[derive(Serialize)]
pub struct ReviewResource {
    pub id: i64,
    pub wine_id: i64,
    pub event_id: i64,
    pub taste: i16,
    pub aroma: i16,
    pub color: i16,
    pub overall_score: Decimal,
    pub comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewer: Option<String>,
    pub created_at: Timestamp,
}

impl From<&TastingReview> for ReviewResource {
    fn from(review: &TastingReview) -> Self {
        Self {
            id: review.id,
            wine_id: review.wine_id,
            event_id: review.event_id,
            taste: review.taste,
            aroma: review.aroma,
            color: review.color,
            overall_score: review.overall_score.clone(),
            comment: review.comment.clone(),
            reviewer: review.user.try_loaded().map(|user| user.login.clone()),
            created_at: review.created_at,
        }
    }
}

/// A user's tasting statistics, computed from their attended bookings and reviews.
#[derive(Serialize)]
pub struct Statistics {
    pub attended_events: u64,
    pub reviewed_wines: u64,
    pub average_score: Option<f64>,
}
