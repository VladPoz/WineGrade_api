pub mod bookings;
pub mod cards;
pub mod favorites;
pub mod statistics;

use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::http::api::{self, Success};
use crate::http::resources::{Statistics, UserResource, WineResource};
use crate::models::{Favorite, User, Wine};

#[derive(Serialize)]
pub struct Profile {
    #[serde(flatten)]
    pub user: UserResource,
    pub favorites: Vec<WineResource>,
    pub statistics: Statistics,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Success<Profile>> {
    Ok(api::ok(
        Profile {
            user: UserResource::from(&user),
            favorites: favorite_wines(&user).await?,
            statistics: actions::statistics::for_user(&user).await?,
        },
        "Request completed successfully.",
    ))
}

pub(crate) async fn favorite_wines(user: &User) -> laravel::Result<Vec<WineResource>> {
    let wine_ids = Favorite::query()
        .filter(Favorite::user_id.eq(user.id))
        .order_by(Favorite::created_at.desc())
        .pluck(Favorite::wine_id)
        .await?;

    let mut wines = Wine::query()
        .scope(Wine::with_details)
        .filter(Wine::id.is_in(&wine_ids))
        .get()
        .await?;
    wines.sort_by_key(|wine| wine_ids.iter().position(|id| *id == wine.id));

    Ok(wines.iter().map(WineResource::from).collect())
}
