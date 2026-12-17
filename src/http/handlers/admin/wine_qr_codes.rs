use laravel::prelude::*;

use crate::actions::qr_codes;
use crate::http::api::{self, Success};
use crate::http::resources::QrCodeResource;
use crate::models::{Event, Wine, WineQrCode};

/// The QR code placed next to a wine at the event; it opens that wine's review page.
pub async fn show(event: Event, wine: Wine) -> laravel::Result<Success<QrCodeResource>> {
    let code = WineQrCode::query()
        .filter(WineQrCode::event_id.eq(event.id) & WineQrCode::wine_id.eq(wine.id))
        .first()
        .await?
        .or_abort(404)?;

    Ok(api::ok(
        qr_codes::wine_resource(&code)?,
        "Request completed successfully.",
    ))
}
