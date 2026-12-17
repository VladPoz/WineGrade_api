use laravel::db::{self, Builder};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{GrapeVariety, TastingReview, WineType, Winery};

#[model]
pub struct Wine {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub winery_id: i64,
    pub country: String,
    pub region: Option<String>,
    pub production_year: i16,
    pub wine_type_id: i64,
    pub grape_variety_id: i64,
    pub alcohol_percentage: Decimal,
    pub image: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub winery: BelongsTo<Winery>,
    #[belongs_to]
    pub wine_type: BelongsTo<WineType>,
    #[belongs_to]
    pub grape_variety: BelongsTo<GrapeVariety>,
    #[has_many]
    pub reviews: HasMany<TastingReview>,
}

impl Wine {
    /// Loads the catalog references and the rating aggregates every wine response shows.
    pub fn with_details(query: Builder<Wine>) -> Builder<Wine> {
        query
            .with((Wine::winery, Wine::wine_type, Wine::grape_variety))
            .with_count(Wine::reviews)
            .with_avg(Wine::reviews, TastingReview::overall_score)
            .with_avg(Wine::reviews, TastingReview::taste)
            .with_avg(Wine::reviews, TastingReview::aroma)
            .with_avg(Wine::reviews, TastingReview::color)
    }

    pub fn by_rating() -> db::Raw {
        db::raw!(
            "coalesce((select avg(tasting_reviews.overall_score) from tasting_reviews where tasting_reviews.wine_id = wines.id), 0)"
        )
    }
}

#[factory(Wine)]
pub struct WineFactory;

impl WineFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Wine> {
        create!(Wine {
            name: fake.words(2),
            description: fake.sentence(),
            winery: Winery::factory(),
            country: fake.country(),
            region: fake.city(),
            production_year: fake.number(1990..=2024) as i16,
            wine_type: WineType::factory(),
            grape_variety: GrapeVariety::factory(),
            alcohol_percentage: fake.decimal(9..=15, 1),
        })
    }

    pub fn named(self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.state(move |wine, _| wine.name(&name))
    }

    pub fn from_year(self, year: i16) -> Self {
        self.state(move |wine, _| wine.production_year(year))
    }
}
