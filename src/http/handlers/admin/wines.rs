use laravel::http::{NoContent, UploadedFile};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions::catalog;
use crate::http::api::{self, Success};
use crate::http::resources::WineResource;
use crate::models::{EventWine, Wine};

#[laravel::input]
#[validate(authenticated)]
pub struct WineForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, max_length(255))]
    pub producer: String,
    #[validate(required, max_length(100))]
    pub country: String,
    #[validate(max_length(100))]
    pub region: Option<String>,
    #[validate(required, between(1800, 2100))]
    pub production_year: i16,
    #[validate(required, max_length(100))]
    pub wine_type: String,
    #[validate(required, max_length(100))]
    pub grape_variety: String,
    #[validate(required, between(0, 100), decimal(0, 1))]
    pub alcohol_percentage: Decimal,
    #[validate(image, max_kilobytes(5120))]
    pub image: Option<UploadedFile>,
}

pub async fn store(Valid(form): Valid<WineForm>) -> laravel::Result<Success<WineResource>> {
    let references = catalog::references(&form.producer, &form.wine_type, &form.grape_variety).await?;
    let image = match form.image {
        Some(file) => Some(photo_url(&file).await?),
        None => None,
    };

    let wine = create!(Wine {
        name: form.name.trim(),
        description: form.description,
        winery: &references.winery,
        country: form.country.trim(),
        region: form.region,
        production_year: form.production_year,
        wine_type: &references.wine_type,
        grape_variety: &references.grape_variety,
        alcohol_percentage: form.alcohol_percentage,
        image: image,
    })
    .await?;

    Ok(api::created(details(wine.id).await?, "The wine was created."))
}

pub async fn update(mut wine: Wine, Valid(form): Valid<WineForm>) -> laravel::Result<Success<WineResource>> {
    let references = catalog::references(&form.producer, &form.wine_type, &form.grape_variety).await?;
    // Without a new file the wine keeps its current photo.
    let image = match form.image {
        Some(file) => Some(photo_url(&file).await?),
        None => wine.image.clone(),
    };

    update!(wine {
        name: form.name.trim(),
        description: form.description,
        winery_id: references.winery.id,
        country: form.country.trim(),
        region: form.region,
        production_year: form.production_year,
        wine_type_id: references.wine_type.id,
        grape_variety_id: references.grape_variety.id,
        alcohol_percentage: form.alcohol_percentage,
        image: image,
    })
    .await?;

    Ok(api::ok(details(wine.id).await?, "The wine was updated."))
}

/// A wine on any event's program is part of that event's history, so it can't be deleted.
pub async fn destroy(wine: Wine) -> laravel::Result<NoContent> {
    let on_program = EventWine::query()
        .filter(EventWine::wine_id.eq(wine.id))
        .exists()
        .await?;

    if on_program {
        laravel::abort!(409, "The wine is on an event's program and can't be deleted.");
    }

    wine.delete().await?;

    Ok(NoContent)
}

/// Keeps the uploaded photo on the public disk and returns its URL, the same form seeded wines use.
// shortcut: replaced photos stay on disk as orphans (seeded wines share files), prune when storage grows
async fn photo_url(file: &UploadedFile) -> laravel::Result<String> {
    let path = file.store("wines").disk("public").await?;

    laravel::storage::disk("public")?.url(&path).await
}

async fn details(id: i64) -> laravel::Result<WineResource> {
    let wine = Wine::query().scope(Wine::with_details).find_or_fail(id).await?;

    Ok(WineResource::from(&wine))
}
