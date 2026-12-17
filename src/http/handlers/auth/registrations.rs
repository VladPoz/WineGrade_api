use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::api::{self, Success};
use crate::http::guards;
use crate::http::resources::UserResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(50), alpha_dash, ascii, unique(User::login))]
    pub login: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// A signed-in user together with the bearer token that authenticates their next requests.
#[derive(Serialize)]
pub struct IssuedToken {
    pub user: UserResource,
    pub token: String,
    pub token_type: &'static str,
}

pub async fn store(Valid(form): Valid<Registration>) -> laravel::Result<Success<IssuedToken>> {
    let user = create!(User {
        login: &form.login,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    let token = guards::issue_token(&user).await?;

    Ok(api::created(
        IssuedToken {
            user: UserResource::from(&user),
            token,
            token_type: "Bearer",
        },
        "Registered successfully.",
    ))
}
