use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use serde::Serialize;

use crate::http::handlers::wines;
use crate::models::{Event, EventPlan, EventSchedule, EventStatus, EventWine};

#[derive(Serialize)]
pub struct PlanResource {
    pub id: i64,
    pub name: String,
    pub wine_count: i16,
    pub duration_minutes: i16,
    pub program: String,
    pub price: Decimal,
}

impl From<&EventPlan> for PlanResource {
    fn from(plan: &EventPlan) -> Self {
        Self {
            id: plan.id,
            name: plan.name.clone(),
            wine_count: plan.wine_count,
            duration_minutes: plan.duration_minutes,
            program: plan.program.clone(),
            price: plan.price.clone(),
        }
    }
}

/// An event in lists: requires `Event::plan` to be loaded.
#[derive(Serialize)]
pub struct EventResource {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub location: String,
    pub address: String,
    pub event_date: Date,
    pub start_time: Time,
    pub end_time: Time,
    pub duration: i16,
    pub capacity: i32,
    pub available_places: i32,
    pub status: EventStatus,
    pub price: Decimal,
    pub plan: PlanResource,
    pub published_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
}

impl From<&Event> for EventResource {
    fn from(event: &Event) -> Self {
        Self {
            id: event.id,
            name: event.name.clone(),
            description: event.description.clone(),
            location: event.location.clone(),
            address: event.address.clone(),
            event_date: event.event_date,
            start_time: event.start_time,
            end_time: event.end_time,
            duration: event.duration,
            capacity: event.capacity,
            available_places: event.available_places,
            status: event.status,
            price: event.plan.price.clone(),
            plan: PlanResource::from(&*event.plan),
            published_at: event.published_at,
            completed_at: event.completed_at,
            cancelled_at: event.cancelled_at,
        }
    }
}

/// A wine as an event presents it, with a link to the wine's own page.
#[derive(Serialize)]
pub struct EventWineResource {
    pub wine_id: i64,
    pub position: i16,
    pub name: String,
    pub producer: String,
    pub wine_type: String,
    pub production_year: i16,
    pub description: Option<String>,
    pub image: Option<String>,
    pub note: Option<String>,
    pub url: String,
}

impl EventWineResource {
    /// Requires `EventWine::wine` with its winery and wine type.
    pub fn from_event_wine(event_wine: &EventWine) -> laravel::Result<Self> {
        let wine = &*event_wine.wine;

        Ok(Self {
            wine_id: wine.id,
            position: event_wine.position,
            name: wine.name.clone(),
            producer: wine.winery.name.clone(),
            wine_type: wine.wine_type.name.clone(),
            production_year: wine.production_year,
            description: wine.description.clone(),
            image: wine.image.clone(),
            note: event_wine.note.clone(),
            url: route!(wines::show, wine.id)?,
        })
    }
}

#[derive(Serialize)]
pub struct ScheduleResource {
    pub id: i64,
    pub starts_at: Time,
    pub title: String,
    pub description: Option<String>,
}

impl From<&EventSchedule> for ScheduleResource {
    fn from(item: &EventSchedule) -> Self {
        Self {
            id: item.id,
            starts_at: item.starts_at,
            title: item.title.clone(),
            description: item.description.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct EventDetail {
    #[serde(flatten)]
    pub event: EventResource,
    pub venue: Venue,
    pub wines: Vec<EventWineResource>,
    pub schedule: Vec<ScheduleResource>,
}

#[derive(Serialize)]
pub struct Venue {
    pub location: String,
    pub address: String,
}

impl EventDetail {
    /// Requires the plan, the wines with their winery and type, and the schedule to be loaded.
    pub fn from_event(event: &Event) -> laravel::Result<Self> {
        let mut wines = event
            .event_wines
            .iter()
            .map(EventWineResource::from_event_wine)
            .collect::<laravel::Result<Vec<_>>>()?;
        wines.sort_by_key(|wine| (wine.position, wine.wine_id));

        let mut schedule: Vec<ScheduleResource> = event.schedules.iter().map(ScheduleResource::from).collect();
        schedule.sort_by_key(|item| (item.starts_at, item.id));

        Ok(Self {
            venue: Venue {
                location: event.location.clone(),
                address: event.address.clone(),
            },
            event: EventResource::from(event),
            wines,
            schedule,
        })
    }
}

/// A QR code: the random token, the link it encodes, and a ready-to-render SVG image.
#[derive(Serialize)]
pub struct QrCodeResource {
    pub token: String,
    pub url: String,
    pub svg: String,
}
