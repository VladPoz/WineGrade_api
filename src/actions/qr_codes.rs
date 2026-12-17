use laravel::model::create;
use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;

use crate::config::vinograde::VinoGrade;
use crate::http::resources::QrCodeResource;
use crate::models::{Event, EventQrCode, EventWine, WineQrCode};

/// The event's public QR code, created the first time the event is published.
pub async fn ensure_event_code(event: &Event) -> laravel::Result<EventQrCode> {
    EventQrCode::first_or_create(
        EventQrCode::event_id.eq(event.id),
        create!(EventQrCode { token: new_token(), .. }),
    )
    .await
}

/// Gives every wine on the event's program its own QR code, and removes codes for wines taken off it.
pub async fn prepare_wine_codes(event: &Event) -> laravel::Result<()> {
    let wine_ids = EventWine::query()
        .filter(EventWine::event_id.eq(event.id))
        .pluck(EventWine::wine_id)
        .await?;

    WineQrCode::query()
        .filter(WineQrCode::event_id.eq(event.id) & WineQrCode::wine_id.is_not_in(&wine_ids))
        .delete()
        .await?;

    for wine_id in wine_ids {
        WineQrCode::first_or_create(
            WineQrCode::event_id.eq(event.id) & WineQrCode::wine_id.eq(wine_id),
            create!(WineQrCode { token: new_token(), .. }),
        )
        .await?;
    }

    Ok(())
}

pub fn event_resource(code: &EventQrCode) -> laravel::Result<QrCodeResource> {
    resource(
        &code.token,
        VinoGrade::current().frontend_link(&format!("events/scan/{}", code.token)),
    )
}

pub fn wine_resource(code: &WineQrCode) -> laravel::Result<QrCodeResource> {
    resource(
        &code.token,
        VinoGrade::current().frontend_link(&format!("tasting/{}", code.token)),
    )
}

fn resource(token: &str, url: String) -> laravel::Result<QrCodeResource> {
    let svg = QrCode::new(url.as_bytes())
        .map_err(|error| laravel::Error::msg(format!("the QR code can't be encoded: {error}")))?
        .render::<svg::Color<'_>>()
        .min_dimensions(256, 256)
        .build();

    Ok(QrCodeResource {
        token: token.to_owned(),
        url,
        svg,
    })
}

/// Tokens are long and random, so a QR code never reveals or allows guessing record IDs.
fn new_token() -> String {
    str::random(48)
}
