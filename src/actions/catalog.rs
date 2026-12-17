use laravel::model::create;

use crate::models::{GrapeVariety, WineType, Winery};

/// The catalog's reference rows for a wine, found by name or created on first use.
pub struct References {
    pub winery: Winery,
    pub wine_type: WineType,
    pub grape_variety: GrapeVariety,
}

pub async fn references(producer: &str, wine_type: &str, grape_variety: &str) -> laravel::Result<References> {
    let winery = Winery::first_or_create(Winery::name.eq(producer.trim()), create!(Winery { .. })).await?;
    let wine_type = WineType::first_or_create(WineType::name.eq(wine_type.trim()), create!(WineType { .. })).await?;
    let grape_variety = GrapeVariety::first_or_create(
        GrapeVariety::name.eq(grape_variety.trim()),
        create!(GrapeVariety { .. }),
    )
    .await?;

    Ok(References {
        winery,
        wine_type,
        grape_variety,
    })
}
