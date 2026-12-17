use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::api::{self, Page, Success};
use crate::http::resources::WineResource;
use crate::models::Wine;

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Name,
    Rating,
}

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Asc,
    Desc,
}

#[laravel::query]
pub struct WineFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    pub year: Option<i16>,
    pub sort: Option<Sort>,
    pub direction: Option<Direction>,
    #[default = 12]
    #[validate(between(1, 50))]
    pub per_page: u64,
}

pub async fn index(Query(filters): Query<WineFilters>) -> laravel::Result<Page<WineResource>> {
    let search = filters.search.trim();
    let sort = filters.sort.unwrap_or(Sort::Name);
    let descending = match (filters.direction, sort) {
        (Some(direction), _) => matches!(direction, Direction::Desc),
        (None, Sort::Rating) => true,
        (None, Sort::Name) => false,
    };

    let query = Wine::query()
        .scope(Wine::with_details)
        .when(!search.is_empty(), |query| query.filter(Wine::name.contains(search)))
        .when_some(filters.year, |query, year| query.filter(Wine::production_year.eq(year)));

    let query = match (sort, descending) {
        (Sort::Name, false) => query.order_by(Wine::name.asc()),
        (Sort::Name, true) => query.order_by(Wine::name.desc()),
        (Sort::Rating, false) => query.order_by(Wine::by_rating().asc()),
        (Sort::Rating, true) => query.order_by(Wine::by_rating().desc()),
    };

    let wines = query.order_by(Wine::id.asc()).paginate(filters.per_page).await?;

    Ok(api::page(
        wines.map(|wine| WineResource::from(&wine)),
        "Request completed successfully.",
    ))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Success<WineResource>> {
    let wine = Wine::query().scope(Wine::with_details).find_or_fail(id).await?;

    Ok(api::ok(WineResource::from(&wine), "Request completed successfully."))
}
