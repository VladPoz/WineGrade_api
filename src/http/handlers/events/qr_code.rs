use laravel::prelude::*;

use crate::actions::qr_codes;
use crate::http::api::{self, Success};
use crate::http::resources::QrCodeResource;
use crate::models::{Event, EventQrCode};

/// The QR code guests scan to open the event's public page.
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Success<QrCodeResource>> {
    let event = Event::find_or_fail(id).await?;
    laravel::abort_if(!event.is_public(), 404)?;

    let code = EventQrCode::first_where(EventQrCode::event_id.eq(event.id))
        .await?
        .or_abort(404)?;

    Ok(api::ok(
        qr_codes::event_resource(&code)?,
        "Request completed successfully.",
    ))
}
