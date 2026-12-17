use std::collections::HashSet;

use laravel::db;
use laravel::http::NoContent;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::validation::invalid;

use crate::actions::events::{self, ProgramItem, ProgramWine};
use crate::http::api::{self, Page, Success};
use crate::http::resources::{EventDetail, EventResource};
use crate::models::{Booking, BookingStatus, Event, EventPlan, EventStatus, EventWine, Wine};

#[laravel::input]
#[validate(authenticated)]
pub struct EventForm {
    #[validate(required, exists(EventPlan::id))]
    pub plan_id: i64,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, max_length(255))]
    pub location: String,
    #[validate(required, max_length(500))]
    pub address: String,
    #[validate(required, today_or_after)]
    pub event_date: Date,
    #[validate(required)]
    pub start_time: Time,
    #[validate(required)]
    pub end_time: Time,
    #[validate(required, between(1, 10000))]
    pub capacity: i32,
    #[validate(max_items(20))]
    pub wines: Option<Vec<WineEntry>>,
    #[validate(max_items(30))]
    pub schedule: Option<Vec<ScheduleEntry>>,
}

impl EventForm {
    fn wines(&self) -> &[WineEntry] {
        self.wines.as_deref().unwrap_or_default()
    }

    fn schedule(&self) -> &[ScheduleEntry] {
        self.schedule.as_deref().unwrap_or_default()
    }
}

#[laravel::input]
pub struct WineEntry {
    #[validate(required, exists(Wine::id))]
    pub wine_id: i64,
    #[validate(max_length(1000))]
    pub note: Option<String>,
}

#[laravel::input]
pub struct ScheduleEntry {
    #[validate(required)]
    pub starts_at: Time,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::query]
pub struct AdminEventFilters {
    pub status: Option<EventStatus>,
    #[default = 20]
    #[validate(between(1, 100))]
    pub per_page: u64,
}

pub async fn index(Query(filters): Query<AdminEventFilters>) -> laravel::Result<Page<EventResource>> {
    let events = Event::query()
        .with(Event::plan)
        .when_some(filters.status, |query, status| query.filter(Event::status.eq(status)))
        .order_by(Event::event_date.desc())
        .order_by(Event::id.desc())
        .paginate(filters.per_page)
        .await?;

    Ok(api::page(
        events.map(|event| EventResource::from(&event)),
        "Request completed successfully.",
    ))
}

pub async fn show(event: Event) -> laravel::Result<Success<EventDetail>> {
    Ok(api::ok(detail(event.id).await?, "Request completed successfully."))
}

pub async fn store(Valid(form): Valid<EventForm>) -> laravel::Result<Success<EventDetail>> {
    let plan = EventPlan::find_or_fail(form.plan_id).await?;
    check_form(&form, &plan, EventStatus::Draft)?;

    let event = db::transaction(async |_| {
        let event = create!(Event {
            plan: &plan,
            name: form.name.trim(),
            description: form.description.clone(),
            location: form.location.trim(),
            address: form.address.trim(),
            event_date: form.event_date,
            start_time: form.start_time,
            end_time: form.end_time,
            duration: minutes_between(form.start_time, form.end_time),
            capacity: form.capacity,
            available_places: form.capacity,
        })
        .await?;

        events::sync_program(&event, &program_wines(&form), &program_items(&form)).await?;

        Ok(event)
    })
    .await?;

    Ok(api::created(
        detail(event.id).await?,
        "The event was created as a draft.",
    ))
}

/// Replaces the event's details and program. Capacity may shrink only down to the places already booked.
pub async fn update(event: Event, Valid(form): Valid<EventForm>) -> laravel::Result<Success<EventDetail>> {
    if !matches!(event.status, EventStatus::Draft | EventStatus::Published) {
        laravel::abort!(409, "Completed or cancelled events can't be edited.");
    }

    let plan = EventPlan::find_or_fail(form.plan_id).await?;
    check_form(&form, &plan, event.status)?;

    db::transaction(async |_| {
        let mut event = Event::query()
            .filter(Event::id.eq(event.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        let booked = Booking::query()
            .filter(Booking::event_id.eq(event.id))
            .filter(Booking::status.is_in([BookingStatus::Confirmed, BookingStatus::Attended]))
            .count()
            .await? as i32;

        if form.capacity < booked {
            invalid!(capacity => format!("The capacity can't be lower than the {booked} places already booked."));
        }

        update!(event {
            plan_id: plan.id,
            name: form.name.trim(),
            description: form.description.clone(),
            location: form.location.trim(),
            address: form.address.trim(),
            event_date: form.event_date,
            start_time: form.start_time,
            end_time: form.end_time,
            duration: minutes_between(form.start_time, form.end_time),
            capacity: form.capacity,
            available_places: form.capacity - booked,
        })
        .await?;

        events::sync_program(&event, &program_wines(&form), &program_items(&form)).await
    })
    .await?;

    Ok(api::ok(detail(event.id).await?, "The event was updated."))
}

/// Only drafts nobody could have booked may be deleted; published events are cancelled instead.
pub async fn destroy(event: Event) -> laravel::Result<NoContent> {
    if event.status != EventStatus::Draft {
        laravel::abort!(
            409,
            "Only draft events can be deleted. Cancel a published event instead."
        );
    }

    event.delete().await?;

    Ok(NoContent)
}

pub(crate) async fn detail(id: i64) -> laravel::Result<EventDetail> {
    let event = Event::query()
        .with((
            Event::plan,
            Event::schedules,
            Event::event_wines.with(EventWine::wine.with((Wine::winery, Wine::wine_type))),
        ))
        .find_or_fail(id)
        .await?;

    EventDetail::from_event(&event)
}

fn check_form(form: &EventForm, plan: &EventPlan, status: EventStatus) -> laravel::Result<()> {
    if form.end_time <= form.start_time {
        invalid!(end_time => "The end time must be after the start time.");
    }

    let mut seen = HashSet::new();
    if !form.wines().iter().all(|wine| seen.insert(wine.wine_id)) {
        invalid!(wines => "Each wine may appear on the program only once.");
    }

    let count = form.wines().len();
    let limit = plan.wine_count as usize;

    if count > limit {
        invalid!(wines => format!("The {} plan includes at most {limit} wines.", plan.name));
    }

    if status == EventStatus::Published && count != limit {
        invalid!(wines => format!("A published {} event needs exactly {limit} wines.", plan.name));
    }

    Ok(())
}

fn program_wines(form: &EventForm) -> Vec<ProgramWine> {
    form.wines()
        .iter()
        .map(|wine| ProgramWine {
            wine_id: wine.wine_id,
            note: wine.note.clone(),
        })
        .collect()
}

fn program_items(form: &EventForm) -> Vec<ProgramItem> {
    form.schedule()
        .iter()
        .map(|item| ProgramItem {
            starts_at: item.starts_at,
            title: item.title.trim().to_owned(),
            description: item.description.clone(),
        })
        .collect()
}

fn minutes_between(start: Time, end: Time) -> i16 {
    let minutes = |time: Time| i16::from(time.hour()) * 60 + i16::from(time.minute());

    minutes(end) - minutes(start)
}
