use crate::http::api::{self, Page};
use crate::http::resources::ReviewResource;
use crate::models::{TastingReview, Wine};

pub async fn index(wine: Wine) -> laravel::Result<Page<ReviewResource>> {
    let reviews = TastingReview::query()
        .with(TastingReview::user)
        .filter(TastingReview::wine_id.eq(wine.id))
        .order_by(TastingReview::created_at.desc())
        .order_by(TastingReview::id.desc())
        .paginate(20)
        .await?;

    Ok(api::page(
        reviews.map(|review| ReviewResource::from(&review)),
        "Request completed successfully.",
    ))
}
