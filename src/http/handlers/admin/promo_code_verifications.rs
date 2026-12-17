use laravel::prelude::*;

use crate::actions::attendance;
use crate::http::api::{self, Success};
use crate::http::resources::PromoCodeCheck;

#[laravel::input]
#[validate(authenticated)]
pub struct PromoCodeLookup {
    #[validate(required, max_length(32))]
    pub code: String,
}

/// Looks up a promo code at the door without using it up.
pub async fn store(Valid(form): Valid<PromoCodeLookup>) -> laravel::Result<Success<PromoCodeCheck>> {
    let check = attendance::check(&form.code).await?;
    let message = check.reason.unwrap_or("The promo code is valid.");

    Ok(api::ok(check, message))
}
