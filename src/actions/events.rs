use laravel::db;
use laravel::model::{row, update};
use laravel::time::civil::Time;
use laravel::validation::invalid;

use super::qr_codes;
use crate::models::{Booking, BookingStatus, Event, EventPlan, EventSchedule, EventStatus, EventWine};

/// A wine on an event's program, in the order the admin listed it.
pub struct ProgramWine {
    pub wine_id: i64,
    pub note: Option<String>,
}

/// One step of an event's tasting schedule.
pub struct ProgramItem {
    pub starts_at: Time,
    pub title: String,
    pub description: Option<String>,
}

/// Replaces the event's wines and schedule, then prepares a QR code for each wine.
pub async fn sync_program(event: &Event, wines: &[ProgramWine], schedule: &[ProgramItem]) -> laravel::Result<()> {
    db::transaction(async |_| {
        EventWine::query()
            .filter(EventWine::event_id.eq(event.id))
            .delete()
            .await?;
        EventSchedule::query()
            .filter(EventSchedule::event_id.eq(event.id))
            .delete()
            .await?;

        if !wines.is_empty() {
            let rows = wines.iter().enumerate().map(|(position, wine)| {
                row!(EventWine {
                    event_id: event.id,
                    wine_id: wine.wine_id,
                    position: position as i16,
                    note: wine.note.clone(),
                })
            });
            EventWine::insert(rows).await?;
        }

        if !schedule.is_empty() {
            let rows = schedule.iter().map(|item| {
                row!(EventSchedule {
                    event_id: event.id,
                    starts_at: item.starts_at,
                    title: item.title.clone(),
                    description: item.description.clone(),
                })
            });
            EventSchedule::insert(rows).await?;
        }

        qr_codes::prepare_wine_codes(event).await
    })
    .await
}

/// Opens a draft for booking once its program matches the plan, and issues its QR codes.
pub async fn publish(mut event: Event) -> laravel::Result<Event> {
    if event.status != EventStatus::Draft {
        laravel::abort!(409, "Only draft events can be published.");
    }

    let plan = EventPlan::find_or_fail(event.plan_id).await?;
    let wines = EventWine::query()
        .filter(EventWine::event_id.eq(event.id))
        .count()
        .await?;

    if wines != plan.wine_count as u64 {
        invalid!(wines => format!(
            "The {} plan needs exactly {} wines, but the event has {wines}.",
            plan.name, plan.wine_count
        ));
    }

    if event.event_date < laravel::time::today() {
        invalid!(event_date => "An event in the past can't be published.");
    }

    db::transaction(async |_| {
        update!(event {
            status: EventStatus::Published,
            published_at: laravel::now(),
        })
        .await?;

        qr_codes::ensure_event_code(&event).await?;
        qr_codes::prepare_wine_codes(&event).await
    })
    .await?;

    Ok(event)
}

/// Marks a published event as held, which opens the review window for its participants.
pub async fn complete(mut event: Event) -> laravel::Result<Event> {
    if event.status != EventStatus::Published {
        laravel::abort!(409, "Only published events can be completed.");
    }

    update!(event {
        status: EventStatus::Completed,
        completed_at: laravel::now(),
    })
    .await?;

    Ok(event)
}

/// Cancels the event together with every booking that was still active.
pub async fn cancel(mut event: Event) -> laravel::Result<Event> {
    if !matches!(event.status, EventStatus::Draft | EventStatus::Published) {
        laravel::abort!(409, "Only draft or published events can be cancelled.");
    }

    db::transaction(async |_| {
        let active = Booking::query()
            .filter(Booking::event_id.eq(event.id))
            .filter(Booking::status.is_in([BookingStatus::Pending, BookingStatus::Confirmed]));

        update!(active {
            status: BookingStatus::Cancelled,
            cancelled_at: laravel::now(),
        })
        .await?;

        let capacity = event.capacity;

        update!(event {
            status: EventStatus::Cancelled,
            cancelled_at: laravel::now(),
            available_places: capacity,
        })
        .await
    })
    .await?;

    Ok(event)
}
