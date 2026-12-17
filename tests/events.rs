use app::models::{Booking, BookingStatus, Event, EventPlan, EventStatus, EventWine, User, Wine};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{ToSpan, today};
use serde_json::Value;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

fn event_payload(plan: &EventPlan, wines: &[Wine]) -> Value {
    json!({
        "plan_id": plan.id,
        "name": "Autumn Reds",
        "description": "An evening of Georgian reds.",
        "location": "VinoGrade Loft",
        "address": "1 Tverskaya St, Moscow",
        "event_date": today().checked_add(10.days()).unwrap().to_string(),
        "start_time": "19:00",
        "end_time": "20:30",
        "capacity": 12,
        "wines": wines.iter().map(|wine| json!({ "wine_id": wine.id, "note": format!("Note on {}", wine.name) })).collect::<Vec<_>>(),
        "schedule": [
            { "starts_at": "19:00", "title": "Welcome" },
            { "starts_at": "19:15", "title": "Tasting", "description": "Three reds, one by one" },
        ],
    })
}

async fn basic_plan() -> laravel::Result<EventPlan> {
    EventPlan::first_where(EventPlan::name.eq("Basic")).await?.or_abort(404)
}

#[laravel::test]
async fn the_plans_are_seeded_with_their_wine_counts(app: Application) -> laravel::Result<()> {
    app.get("/api/plans").await.assert_ok().assert_json(json!({
        "data": [
            { "name": "Basic", "wine_count": 3, "duration_minutes": 60, "price": "15000.00" },
            { "name": "Standard", "wine_count": 5, "duration_minutes": 90, "price": "25000.00" },
            { "name": "Premium", "wine_count": 8, "duration_minutes": 120, "price": "55000.00" },
        ],
    }));

    Ok(())
}

#[laravel::test]
async fn admins_create_and_publish_an_event(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let plan = basic_plan().await?;
    let wines = Wine::factory().count(3).create().await?;

    let response = app
        .post("/api/admin/events")
        .acting_as(&admin)
        .json(event_payload(&plan, &wines))
        .await;

    response
        .assert_created()
        .assert_json(json!({
            "data": {
                "status": "draft",
                "duration": 90,
                "capacity": 12,
                "available_places": 12,
                "price": "15000.00",
                "plan": { "name": "Basic" },
                "venue": { "location": "VinoGrade Loft" },
                "schedule": [{ "title": "Welcome" }, { "title": "Tasting" }],
            },
        }))
        .assert_json_count_at("data.wines", 3);

    let id = response.json()["data"]["id"].as_i64().unwrap();

    app.get(format!("/api/events/{id}")).await.assert_not_found();

    app.post(format!("/api/admin/events/{id}/publish"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.status", "published");

    app.get(format!("/api/events/{id}")).await.assert_ok();
    app.assert_database_has("event_qr_codes", json!({ "event_id": id }))
        .await;

    for wine in &wines {
        app.assert_database_has("wine_qr_codes", json!({ "event_id": id, "wine_id": wine.id }))
            .await;
    }

    Ok(())
}

#[laravel::test]
async fn an_event_cannot_have_more_wines_than_its_plan(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let plan = basic_plan().await?;
    let wines = Wine::factory().count(4).create().await?;

    app.post("/api/admin/events")
        .acting_as(&admin)
        .json(event_payload(&plan, &wines))
        .await
        .assert_invalid(&["wines"]);

    Ok(())
}

#[laravel::test]
async fn an_event_is_published_only_with_its_full_program(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let plan = basic_plan().await?;
    let wines = Wine::factory().count(2).create().await?;

    let response = app
        .post("/api/admin/events")
        .acting_as(&admin)
        .json(event_payload(&plan, &wines))
        .await;
    let id = response.json()["data"]["id"].as_i64().unwrap();

    app.post(format!("/api/admin/events/{id}/publish"))
        .acting_as(&admin)
        .await
        .assert_invalid(&["wines"]);

    Ok(())
}

#[laravel::test]
async fn event_times_and_fields_are_validated(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/api/admin/events")
        .acting_as(&admin)
        .json(json!({ "plan_id": 999999, "start_time": "20:00", "end_time": "19:00", "event_date": "2000-01-01", "capacity": 0 }))
        .await
        .assert_invalid(&["plan_id", "name", "location", "address", "event_date", "capacity"]);

    let mut payload = event_payload(&basic_plan().await?, &[]);
    payload["start_time"] = json!("20:00");
    payload["end_time"] = json!("19:00");

    app.post("/api/admin/events")
        .acting_as(&admin)
        .json(payload)
        .await
        .assert_invalid(&["end_time"]);

    Ok(())
}

#[laravel::test]
async fn the_public_event_page_shows_wines_schedule_venue_price_and_places(app: Application) -> laravel::Result<()> {
    let event = Event::factory().published().with_places(7).create().await?;
    let wine = Wine::factory().named("Rkatsiteli").create().await?;
    create!(EventWine {
        event: &event,
        wine: &wine,
        position: 0_i16,
        note: "Crisp and amber"
    })
    .await?;

    let response = app.get(format!("/api/events/{}", event.id)).await;

    response.assert_ok().assert_json(json!({
        "success": true,
        "data": {
            "id": event.id,
            "available_places": 7,
            "venue": { "location": event.location, "address": event.address },
            "wines": [{ "wine_id": wine.id, "name": "Rkatsiteli", "note": "Crisp and amber" }],
        },
    }));

    let link = response.json()["data"]["wines"][0]["url"].as_str().unwrap().to_owned();
    assert!(link.ends_with(&format!("/api/wines/{}", wine.id)));

    app.get(format!("/api/events/{}/wines", event.id))
        .await
        .assert_json_count_at("data", 1);
    app.get(format!("/api/events/{}/schedule", event.id)).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_event_list_hides_drafts(app: Application) -> laravel::Result<()> {
    Event::factory().published().create().await?;
    Event::factory().create().await?;

    app.get("/api/events").await.assert_ok().assert_json_path("total", 1);

    Ok(())
}

#[laravel::test]
async fn admins_change_plan_prices(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let plan = basic_plan().await?;

    app.put(format!("/api/admin/plans/{}", plan.id))
        .acting_as(&admin)
        .json(json!({ "price": "1750.50" }))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "name": "Basic", "wine_count": 3, "price": "1750.50" } }));

    app.post("/api/admin/plans")
        .acting_as(&admin)
        .json(json!({ "name": "Grand", "wine_count": 10, "duration_minutes": 150, "program": "Ten wines.", "price": 6000 }))
        .await
        .assert_created();

    app.post("/api/admin/plans")
        .acting_as(&admin)
        .json(json!({ "name": "Basic", "wine_count": 0, "duration_minutes": 60, "program": "x", "price": -1 }))
        .await
        .assert_invalid(&["name", "wine_count", "price"]);

    Ok(())
}

#[laravel::test]
async fn completing_and_cancelling_follow_the_event_lifecycle(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let draft = Event::factory().create().await?;
    let published = Event::factory().published().create().await?;

    app.post(format!("/api/admin/events/{}/complete", draft.id))
        .acting_as(&admin)
        .await
        .assert_status(409);

    app.post(format!("/api/admin/events/{}/complete", published.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.status", "completed");

    app.post(format!("/api/admin/events/{}/cancel", published.id))
        .acting_as(&admin)
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn cancelling_an_event_cancels_its_bookings(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let event = Event::factory().published().with_places(10).create().await?;
    let booking = Booking::factory()
        .confirmed()
        .for_(Booking::event, &event)
        .create()
        .await?;

    app.post(format!("/api/admin/events/{}/cancel", event.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.status", "cancelled");

    let booking = Booking::find_or_fail(booking.id).await?;
    assert_eq!(booking.status, BookingStatus::Cancelled);
    assert_eq!(Event::find_or_fail(event.id).await?.status, EventStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn only_draft_events_can_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let draft = Event::factory().create().await?;
    let published = Event::factory().published().create().await?;

    app.delete(format!("/api/admin/events/{}", published.id))
        .acting_as(&admin)
        .await
        .assert_status(409);
    app.delete(format!("/api/admin/events/{}", draft.id))
        .acting_as(&admin)
        .await
        .assert_no_content();

    Ok(())
}
