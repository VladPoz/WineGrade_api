use laravel::model::create;
use laravel::prelude::*;

use crate::http::api::{self, Success};
use crate::http::resources::WineResource;
use crate::models::{Favorite, User, Wine};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Success<Vec<WineResource>>> {
    Ok(api::ok(
        super::favorite_wines(&user).await?,
        "Request completed successfully.",
    ))
}

/// Adding a wine that is already a favorite succeeds without creating a duplicate.
pub async fn store(Authenticated(user): Authenticated<User>, wine: Wine) -> laravel::Result<Success<Option<()>>> {
    Favorite::first_or_create(
        Favorite::user_id.eq(user.id) & Favorite::wine_id.eq(wine.id),
        create!(Favorite { .. }),
    )
    .await?;

    Ok(api::created(None, "The wine was added to your favorites."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, wine: Wine) -> laravel::Result<Success<Option<()>>> {
    Favorite::query()
        .filter(Favorite::user_id.eq(user.id) & Favorite::wine_id.eq(wine.id))
        .delete()
        .await?;

    Ok(api::ok(None, "The wine was removed from your favorites."))
}
