use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::registrations::IssuedToken;
use crate::http::api::{self, Success};
use crate::http::guards;
use crate::http::resources::UserResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

/// Logs in with an email and password, counting only failed attempts against the rate limit.
pub async fn store(credentials: ValidRequest<Credentials>) -> laravel::Result<Success<IssuedToken>> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", credentials.email, credentials.request().ip());

    rate_limit::check(&key, limit).await??;

    let user = match User::first_where(User::email.eq(&credentials.email)).await? {
        Some(user) if hash::check(credentials.password.as_str(), &user.password).await => Some(user),
        Some(_) => None,
        None => {
            // Hash anyway, so an unknown email takes as long to reject as a wrong password.
            hash::make(&credentials.password).await?;
            None
        }
    };

    let Some(user) = user else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    let token = guards::issue_token(&user).await?;

    Ok(api::ok(
        IssuedToken {
            user: UserResource::from(&user),
            token,
            token_type: "Bearer",
        },
        "Logged in successfully.",
    ))
}

/// Logs out by revoking the token this request was made with.
pub async fn destroy(request: Request) -> laravel::Result<Success<Option<()>>> {
    guards::revoke_token(&request).await?;

    Ok(api::ok(None, "Logged out successfully."))
}
