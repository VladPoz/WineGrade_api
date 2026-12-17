use laravel::prelude::*;

use crate::http::api::{self, Success};
use crate::http::resources::UserResource;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Success<UserResource> {
    api::ok(UserResource::from(&user), "Request completed successfully.")
}
