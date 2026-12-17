use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::http::api::{self, Success};
use crate::http::resources::PlanResource;
use crate::models::EventPlan;

#[laravel::input]
#[validate(authenticated)]
pub struct NewPlan {
    #[validate(required, max_length(50), unique(EventPlan::name))]
    pub name: String,
    #[validate(required, between(1, 20))]
    pub wine_count: i16,
    #[validate(required, between(15, 600))]
    pub duration_minutes: i16,
    #[validate(required, max_length(5000))]
    pub program: String,
    #[validate(required, between(0, 1000000), decimal(0, 2))]
    pub price: Decimal,
}

#[laravel::input(fills = EventPlan)]
#[validate(authenticated)]
pub struct PlanChanges {
    #[validate(required, max_length(50), unique(EventPlan::name, ignore = route("event_plan")))]
    pub name: Sometimes<String>,
    #[validate(required, between(1, 20))]
    pub wine_count: Sometimes<i16>,
    #[validate(required, between(15, 600))]
    pub duration_minutes: Sometimes<i16>,
    #[validate(required, max_length(5000))]
    pub program: Sometimes<String>,
    #[validate(required, between(0, 1000000), decimal(0, 2))]
    pub price: Sometimes<Decimal>,
}

pub async fn index() -> laravel::Result<Success<Vec<PlanResource>>> {
    let plans = EventPlan::query()
        .order_by(EventPlan::price.asc())
        .order_by(EventPlan::id.asc())
        .get()
        .await?;

    Ok(api::ok(
        plans.iter().map(PlanResource::from).collect(),
        "Request completed successfully.",
    ))
}

pub async fn store(Valid(form): Valid<NewPlan>) -> laravel::Result<Success<PlanResource>> {
    let plan = create!(EventPlan {
        name: form.name.trim(),
        wine_count: form.wine_count,
        duration_minutes: form.duration_minutes,
        program: form.program,
        price: form.price,
    })
    .await?;

    Ok(api::created(PlanResource::from(&plan), "The plan was created."))
}

/// Changing a plan's price affects new bookings only: existing bookings keep the amount they paid.
pub async fn update(
    mut event_plan: EventPlan,
    Valid(changes): Valid<PlanChanges>,
) -> laravel::Result<Success<PlanResource>> {
    update!(event_plan { ..changes }).await?;

    Ok(api::ok(PlanResource::from(&event_plan), "The plan was updated."))
}
