use laravel::prelude::*;

use crate::http::api::{self, Success};
use crate::http::resources::{EventDetail, ScheduleResource};

pub async fn index(Params(id): Params<i64>) -> laravel::Result<Success<Vec<ScheduleResource>>> {
    let event = super::find_public(id).await?;

    Ok(api::ok(
        EventDetail::from_event(&event)?.schedule,
        "Request completed successfully.",
    ))
}
