use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::tasting;
use crate::http::api::{self, Success};
use crate::http::resources::{EventResource, WineResource};
use crate::models::{User, WineQrCode};

/// What the review page shows after a wine's QR code is scanned.
#[derive(Serialize)]
pub struct ReviewForm {
    pub token: String,
    pub event: EventResource,
    pub wine: WineResource,
    pub can_review: bool,
    pub reviews_close_at: Timestamp,
    pub criteria: [&'static str; 3],
    pub scale: [i16; 2],
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(token): Params<String>,
) -> laravel::Result<Success<ReviewForm>> {
    let code = find(&token).await?;
    let access = tasting::authorize(&user, &code).await?;

    Ok(api::ok(
        ReviewForm {
            token: code.token.clone(),
            event: EventResource::from(&access.event),
            wine: WineResource::from(&access.wine),
            can_review: true,
            reviews_close_at: access.closes_at,
            criteria: ["taste", "aroma", "color"],
            scale: [1, 5],
        },
        "You may review this wine.",
    ))
}

pub(crate) async fn find(token: &str) -> laravel::Result<WineQrCode> {
    WineQrCode::first_where(WineQrCode::token.eq(token))
        .await?
        .or_abort(404)
}
