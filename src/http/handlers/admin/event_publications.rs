use crate::actions::events;
use crate::http::api::{self, Success};
use crate::http::resources::EventDetail;
use crate::models::Event;

pub async fn store(event: Event) -> laravel::Result<Success<EventDetail>> {
    let event = events::publish(event).await?;

    Ok(api::ok(
        super::events::detail(event.id).await?,
        "The event was published and its QR codes were generated.",
    ))
}
