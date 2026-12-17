use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Event, User, Wine};

#[model]
pub struct TastingReview {
    pub id: i64,
    pub user_id: i64,
    pub event_id: i64,
    pub wine_id: i64,
    pub taste: i16,
    pub aroma: i16,
    pub color: i16,
    pub overall_score: Decimal,
    pub comment: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub event: BelongsTo<Event>,
    #[belongs_to]
    pub wine: BelongsTo<Wine>,
}

impl TastingReview {
    /// A reviewer's overall score: the mean of the three criteria, rounded to two places.
    pub fn overall(taste: i16, aroma: i16, color: i16) -> Decimal {
        (Decimal::from(taste + aroma + color) / Decimal::from(3)).round(2)
    }
}

#[factory(TastingReview)]
pub struct TastingReviewFactory;

impl TastingReviewFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TastingReview> {
        create!(TastingReview {
            user: User::factory(),
            event: Event::factory(),
            wine: Wine::factory(),
            taste: 4_i16,
            aroma: 4_i16,
            color: 4_i16,
            overall_score: Decimal::from(4),
        })
    }

    pub fn scored(self, taste: i16, aroma: i16, color: i16) -> Self {
        self.state(move |review, _| {
            review
                .taste(taste)
                .aroma(aroma)
                .color(color)
                .overall_score(TastingReview::overall(taste, aroma, color))
        })
    }
}
