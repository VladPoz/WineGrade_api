use app::models::{Booking, Event, EventQrCode, EventWine, TastingReview, User, Wine, WineQrCode};
use laravel::model::create;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

struct Tasting {
    event: Event,
    wine: Wine,
    token: String,
    guest: User,
}

/// A completed event with one wine on its program and a guest whose attendance was confirmed.
async fn tasting() -> laravel::Result<Tasting> {
    let event = Event::factory().completed().create().await?;
    let wine = Wine::factory().create().await?;
    create!(EventWine {
        event: &event,
        wine: &wine,
        position: 0_i16
    })
    .await?;

    let token = str::random(48);
    create!(WineQrCode {
        event: &event,
        wine: &wine,
        token: &token
    })
    .await?;

    let guest = User::factory().create().await?;
    Booking::factory()
        .attended()
        .for_(Booking::user, &guest)
        .for_(Booking::event, &event)
        .create()
        .await?;

    Ok(Tasting {
        event,
        wine,
        token,
        guest,
    })
}

fn review(taste: i16, aroma: i16, color: i16) -> serde_json::Value {
    json!({ "taste": taste, "aroma": aroma, "color": color, "comment": "Bright cherry, long finish" })
}

#[laravel::test]
async fn a_published_event_has_a_qr_code_for_its_public_page(app: Application) -> laravel::Result<()> {
    let event = Event::factory().published().create().await?;
    create!(EventQrCode {
        event: &event,
        token: "event-token-abcdefghijklmnopqrstuvwxyz0123"
    })
    .await?;

    let response = app.get(format!("/api/events/{}/qr", event.id)).await;

    response
        .assert_ok()
        .assert_json_path_where("data.svg", |svg: String| svg.contains("<svg"))
        .assert_json_path_where("data.url", |url: String| {
            url.ends_with("/events/scan/event-token-abcdefghijklmnopqrstuvwxyz0123")
        });

    app.get("/api/events/scan/event-token-abcdefghijklmnopqrstuvwxyz0123")
        .await
        .assert_ok()
        .assert_json_path("data.id", event.id);

    let draft = Event::factory().create().await?;
    app.get(format!("/api/events/{}/qr", draft.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn wine_qr_codes_use_random_tokens_and_are_shown_to_admins(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;
    let admin = User::factory().admin().create().await?;
    let url = format!("/api/events/{}/wines/{}/qr", tasting.event.id, tasting.wine.id);

    assert!(tasting.token.len() >= 32);

    app.get(&url).acting_as(&tasting.guest).await.assert_forbidden();

    app.get(&url)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.token", tasting.token.as_str())
        .assert_json_path_where("data.url", |url: String| {
            url.ends_with(&format!("/tasting/{}", tasting.token))
        });

    Ok(())
}

#[laravel::test]
async fn a_participant_scans_a_wine_and_reviews_it(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;

    app.get(format!("/api/tasting/scan/{}", tasting.token))
        .acting_as(&tasting.guest)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "can_review": true, "wine": { "id": tasting.wine.id }, "event": { "id": tasting.event.id } } }));

    app.post(format!("/api/tasting/{}/review", tasting.token))
        .acting_as(&tasting.guest)
        .json(review(5, 4, 5))
        .await
        .assert_created()
        .assert_json(json!({
            "data": {
                "review": { "taste": 5, "aroma": 4, "color": 5, "overall_score": "4.67" },
                "wine_rating": { "average": 4.67, "taste": 5.0, "aroma": 4.0, "color": 5.0, "reviews_count": 1 },
            },
        }));

    app.assert_database_has(
        "tasting_reviews",
        json!({ "user_id": tasting.guest.id, "wine_id": tasting.wine.id, "event_id": tasting.event.id, "overall_score": "4.67" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_wine_is_reviewed_only_once_per_event(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;
    let url = format!("/api/tasting/{}/review", tasting.token);

    app.post(&url)
        .acting_as(&tasting.guest)
        .json(review(4, 4, 4))
        .await
        .assert_created();
    app.post(&url)
        .acting_as(&tasting.guest)
        .json(review(1, 1, 1))
        .await
        .assert_status(409);

    assert_eq!(TastingReview::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn scores_must_be_between_one_and_five(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;

    app.post(format!("/api/tasting/{}/review", tasting.token))
        .acting_as(&tasting.guest)
        .json(json!({ "taste": 0, "aroma": 6 }))
        .await
        .assert_invalid(&["taste", "aroma", "color"]);

    Ok(())
}

#[laravel::test]
async fn only_guests_with_confirmed_attendance_may_review(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;
    let booked_only = User::factory().create().await?;
    Booking::factory()
        .confirmed()
        .for_(Booking::user, &booked_only)
        .for_(Booking::event, &tasting.event)
        .create()
        .await?;
    let stranger = User::factory().create().await?;
    let url = format!("/api/tasting/{}/review", tasting.token);

    app.post(&url)
        .acting_as(&booked_only)
        .json(review(5, 5, 5))
        .await
        .assert_forbidden();
    app.post(&url)
        .acting_as(&stranger)
        .json(review(5, 5, 5))
        .await
        .assert_forbidden();
    app.post(&url).json(review(5, 5, 5)).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn reviews_open_only_after_the_event_is_completed(app: Application) -> laravel::Result<()> {
    let event = Event::factory().published().create().await?;
    let wine = Wine::factory().create().await?;
    create!(EventWine {
        event: &event,
        wine: &wine,
        position: 0_i16
    })
    .await?;
    create!(WineQrCode {
        event: &event,
        wine: &wine,
        token: "published-event-token-0123456789abcdef"
    })
    .await?;
    let guest = User::factory().create().await?;
    Booking::factory()
        .attended()
        .for_(Booking::user, &guest)
        .for_(Booking::event, &event)
        .create()
        .await?;

    app.post("/api/tasting/published-event-token-0123456789abcdef/review")
        .acting_as(&guest)
        .json(review(5, 5, 5))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_review_window_closes_after_the_configured_hours(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;

    app.travel(25.hours());

    app.post(format!("/api/tasting/{}/review", tasting.token))
        .acting_as(&tasting.guest)
        .json(review(5, 5, 5))
        .await
        .assert_forbidden()
        .assert_json_path("message", "The review period for this event has ended.");

    Ok(())
}

#[laravel::test]
async fn unknown_tokens_and_wines_off_the_program_are_not_found(app: Application) -> laravel::Result<()> {
    let tasting = tasting().await?;

    app.get("/api/tasting/scan/does-not-exist")
        .acting_as(&tasting.guest)
        .await
        .assert_not_found();

    let other_wine = Wine::factory().create().await?;
    create!(WineQrCode {
        event: &tasting.event,
        wine: &other_wine,
        token: "off-program-token-0123456789abcdefghij"
    })
    .await?;

    app.get("/api/tasting/scan/off-program-token-0123456789abcdefghij")
        .acting_as(&tasting.guest)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_overall_score_is_the_mean_of_the_three_criteria() {
    assert_eq!(TastingReview::overall(5, 4, 5).to_string(), "4.67");
    assert_eq!(TastingReview::overall(3, 3, 3).to_string(), "3.00");
    assert_eq!(TastingReview::overall(1, 2, 2).to_string(), "1.67");
}
