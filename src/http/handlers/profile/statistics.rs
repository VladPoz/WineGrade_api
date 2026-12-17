use laravel::prelude::*;

use crate::actions::statistics;
use crate::http::api::{self, Success};
use crate::http::resources::Statistics;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Success<Statistics>> {
    Ok(api::ok(
        statistics::for_user(&user).await?,
        "Request completed successfully.",
    ))
}
