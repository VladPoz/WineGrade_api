use laravel::prelude::*;
use serde::Serialize;

use super::scans::{self, ReviewForm};
use crate::actions::tasting::{self, Scores};
use crate::http::api::{self, Success};
use crate::http::resources::{RatingResource, ReviewResource};
use crate::models::{User, Wine};

#[laravel::input]
#[validate(authenticated)]
pub struct NewReview {
    #[validate(required, between(1, 5))]
    pub taste: i16,
    #[validate(required, between(1, 5))]
    pub aroma: i16,
    #[validate(required, between(1, 5))]
    pub color: i16,
    #[validate(max_length(2000))]
    pub comment: Option<String>,
}

#[derive(Serialize)]
pub struct SubmittedReview {
    pub review: ReviewResource,
    pub wine_rating: RatingResource,
}

pub async fn show(user: Authenticated<User>, params: Params<String>) -> laravel::Result<Success<ReviewForm>> {
    scans::show(user, params).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(token): Params<String>,
    Valid(form): Valid<NewReview>,
) -> laravel::Result<Success<SubmittedReview>> {
    let code = scans::find(&token).await?;
    let access = tasting::authorize(&user, &code).await?;

    let review = tasting::submit(
        &user,
        &access,
        Scores {
            taste: form.taste,
            aroma: form.aroma,
            color: form.color,
            comment: form
                .comment
                .map(|comment| comment.trim().to_owned())
                .filter(|comment| !comment.is_empty()),
        },
    )
    .await?;

    let wine = Wine::query()
        .scope(Wine::with_details)
        .find_or_fail(review.wine_id)
        .await?;

    Ok(api::created(
        SubmittedReview {
            review: ReviewResource::from(&review),
            wine_rating: RatingResource::from(&wine),
        },
        "Thank you, your review was saved.",
    ))
}
