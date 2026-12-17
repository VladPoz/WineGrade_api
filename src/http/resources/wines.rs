use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use super::round2;
use crate::models::{TastingReview, Wine};

#[derive(Serialize)]
pub struct WineResource {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub producer: String,
    pub country: String,
    pub region: Option<String>,
    pub production_year: i16,
    pub wine_type: String,
    pub grape_variety: String,
    pub alcohol_percentage: Decimal,
    pub image: Option<String>,
    pub rating: RatingResource,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Averages computed from real user reviews; every value is `null` until the wine has a review.
#[derive(Serialize)]
pub struct RatingResource {
    pub average: Option<f64>,
    pub taste: Option<f64>,
    pub aroma: Option<f64>,
    pub color: Option<f64>,
    pub reviews_count: u64,
}

impl From<&Wine> for WineResource {
    fn from(wine: &Wine) -> Self {
        Self {
            id: wine.id,
            name: wine.name.clone(),
            description: wine.description.clone(),
            producer: wine.winery.name.clone(),
            country: wine.country.clone(),
            region: wine.region.clone(),
            production_year: wine.production_year,
            wine_type: wine.wine_type.name.clone(),
            grape_variety: wine.grape_variety.name.clone(),
            alcohol_percentage: wine.alcohol_percentage.clone(),
            image: wine.image.clone(),
            rating: RatingResource::from(wine),
            created_at: wine.created_at,
            updated_at: wine.updated_at,
        }
    }
}

impl From<&Wine> for RatingResource {
    fn from(wine: &Wine) -> Self {
        Self {
            average: wine.reviews.avg(TastingReview::overall_score).map(round2),
            taste: wine.reviews.avg(TastingReview::taste).map(round2),
            aroma: wine.reviews.avg(TastingReview::aroma).map(round2),
            color: wine.reviews.avg(TastingReview::color).map(round2),
            reviews_count: wine.reviews.count(),
        }
    }
}
