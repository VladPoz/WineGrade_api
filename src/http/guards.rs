use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};

/// Authenticates API requests by the bearer token issued at login or registration.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut token) = ApiToken::query()
            .with(ApiToken::user)
            .filter(ApiToken::token.eq(hash(token)))
            .first()
            .await?
        else {
            return Ok(None);
        };

        let user = (*token.user).clone();
        update!(token {
            last_used_at: laravel::now()
        })
        .await?;

        Ok(Some(user))
    }
}

/// Issues a new plain-text token for the user, keeping only its hash in the database.
pub async fn issue_token(user: &User) -> laravel::Result<String> {
    let plain = str::random(64);

    laravel::model::create!(ApiToken {
        user: user,
        token: hash(&plain),
    })
    .await?;

    Ok(plain)
}

/// Revokes the token the request was authenticated with.
pub async fn revoke_token(request: &Request) -> laravel::Result<()> {
    if let Some(token) = request.bearer_token() {
        ApiToken::query()
            .filter(ApiToken::token.eq(hash(token)))
            .delete()
            .await?;
    }

    Ok(())
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
