use laravel::prelude::*;

use crate::http::api::{self, Success};
use crate::http::resources::EventDetail;
use crate::models::EventQrCode;

/// Resolves a scanned event QR code to the event it opens.
pub async fn show(Params(token): Params<String>) -> laravel::Result<Success<EventDetail>> {
    let code = EventQrCode::first_where(EventQrCode::token.eq(&token))
        .await?
        .or_abort(404)?;
    let event = super::find_public(code.event_id).await?;

    Ok(api::ok(
        EventDetail::from_event(&event)?,
        "Request completed successfully.",
    ))
}
