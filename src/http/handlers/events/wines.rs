use laravel::prelude::*;

use crate::http::api::{self, Success};
use crate::http::resources::EventWineResource;

pub async fn index(Params(id): Params<i64>) -> laravel::Result<Success<Vec<EventWineResource>>> {
    let event = super::find_public(id).await?;
    let detail = crate::http::resources::EventDetail::from_event(&event)?;

    Ok(api::ok(detail.wines, "Request completed successfully."))
}
