use crate::actions::statistics::{self, EventStatistics};
use crate::http::api::{self, Success};
use crate::models::Event;

pub async fn show(event: Event) -> laravel::Result<Success<EventStatistics>> {
    Ok(api::ok(
        statistics::for_event(&event).await?,
        "Request completed successfully.",
    ))
}
