pub mod qr_code;
pub mod scans;
pub mod schedule;
pub mod wines;

use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::http::api::{self, Page, Success};
use crate::http::resources::{EventDetail, EventResource};
use crate::models::{Event, EventStatus, EventWine, Wine};

#[laravel::query]
pub struct EventFilters {
    pub from: Option<Date>,
    pub to: Option<Date>,
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    #[default = 12]
    #[validate(between(1, 50))]
    pub per_page: u64,
}

/// Lists published, completed, and cancelled events; drafts stay private to administrators.
pub async fn index(Query(filters): Query<EventFilters>) -> laravel::Result<Page<EventResource>> {
    let search = filters.search.trim();

    let events = Event::query()
        .with(Event::plan)
        .filter(Event::status.ne(EventStatus::Draft))
        .when(!search.is_empty(), |query| query.filter(Event::name.contains(search)))
        .when_some(filters.from, |query, from| query.filter(Event::event_date.ge(from)))
        .when_some(filters.to, |query, to| query.filter(Event::event_date.le(to)))
        .order_by(Event::event_date.asc())
        .order_by(Event::start_time.asc())
        .order_by(Event::id.asc())
        .paginate(filters.per_page)
        .await?;

    Ok(api::page(
        events.map(|event| EventResource::from(&event)),
        "Request completed successfully.",
    ))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Success<EventDetail>> {
    let event = find_public(id).await?;

    Ok(api::ok(
        EventDetail::from_event(&event)?,
        "Request completed successfully.",
    ))
}

/// Finds a non-draft event with everything its public page shows.
pub(crate) async fn find_public(id: i64) -> laravel::Result<Event> {
    let event = Event::query()
        .with((
            Event::plan,
            Event::schedules,
            Event::event_wines.with(EventWine::wine.with((Wine::winery, Wine::wine_type))),
        ))
        .find_or_fail(id)
        .await?;

    laravel::abort_if(!event.is_public(), 404)?;

    Ok(event)
}
