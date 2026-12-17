use app::models::{Booking, BookingStatus, Event, EventPlan, PromoCode, User, UserCard};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn open_event(places: i32) -> laravel::Result<Event> {
    Event::factory().published().with_places(places).create().await
}

async fn customer() -> laravel::Result<(User, UserCard)> {
    let user = User::factory().create().await?;
    let card = UserCard::factory().for_(UserCard::user, &user).create().await?;

    Ok((user, card))
}

#[laravel::test]
async fn booking_confirms_a_place_with_a_simulated_payment_and_a_promo_code(app: Application) -> laravel::Result<()> {
    let event = open_event(10).await?;
    let (user, card) = customer().await?;

    let response = app
        .post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": card.id }))
        .await;

    response
        .assert_created()
        .assert_json(json!({
            "success": true,
            "data": {
                "status": "confirmed",
                "event": { "id": event.id, "available_places": 9 },
                "payments": [{ "status": "simulated", "is_real_transaction": false, "card": { "last_four": "4242" } }],
            },
        }))
        .assert_json_path_where("data.promo_code", |code: String| code.starts_with("VG-"))
        .assert_json_path_where("data.payment_notice", |notice: String| {
            notice.contains("no real transaction")
        });

    assert_eq!(Event::find_or_fail(event.id).await?.available_places, 9);
    app.assert_database_has("payments", json!({ "user_id": user.id, "status": "simulated" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_paid_event_requires_one_of_the_users_cards(app: Application) -> laravel::Result<()> {
    let event = open_event(10).await?;
    let (user, _) = customer().await?;
    let (_, someone_elses_card) = customer().await?;

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id }))
        .await
        .assert_invalid(&["card_id"]);

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": someone_elses_card.id }))
        .await
        .assert_invalid(&["card_id"]);

    Ok(())
}

#[laravel::test]
async fn a_free_event_is_booked_without_a_card(app: Application) -> laravel::Result<()> {
    let event = Event::factory()
        .published()
        .for_(Event::plan, EventPlan::factory().free())
        .create()
        .await?;
    let user = User::factory().create().await?;

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id }))
        .await
        .assert_created()
        .assert_json_path("data.amount", "0.00");

    Ok(())
}

#[laravel::test]
async fn a_declined_demo_card_cancels_the_booking_and_keeps_the_place(app: Application) -> laravel::Result<()> {
    let event = open_event(5).await?;
    let user = User::factory().create().await?;
    let card = UserCard::factory()
        .declining()
        .for_(UserCard::user, &user)
        .create()
        .await?;

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": card.id }))
        .await
        .assert_status(422)
        .assert_json(
            json!({ "success": false, "data": { "status": "cancelled", "payments": [{ "status": "failed" }] } }),
        );

    assert_eq!(Event::find_or_fail(event.id).await?.available_places, 5);
    app.assert_database_has("payments", json!({ "user_id": user.id, "status": "failed" }))
        .await;
    app.assert_database_missing("promo_codes", json!({})).await;

    Ok(())
}

#[laravel::test]
async fn a_user_cannot_book_the_same_event_twice(app: Application) -> laravel::Result<()> {
    let event = open_event(10).await?;
    let (user, card) = customer().await?;
    let booking = json!({ "event_id": event.id, "card_id": card.id });

    app.post("/api/bookings")
        .acting_as(&user)
        .json(booking.clone())
        .await
        .assert_created();
    app.post("/api/bookings")
        .acting_as(&user)
        .json(booking)
        .await
        .assert_status(409);

    assert_eq!(Event::find_or_fail(event.id).await?.available_places, 9);

    Ok(())
}

#[laravel::test]
async fn full_completed_cancelled_and_draft_events_cannot_be_booked(app: Application) -> laravel::Result<()> {
    let (user, card) = customer().await?;
    let full = open_event(0).await?;
    let completed = Event::factory().completed().create().await?;
    let cancelled = Event::factory().cancelled().create().await?;
    let draft = Event::factory().create().await?;

    for (event, status) in [(&full, 409), (&completed, 409), (&cancelled, 409), (&draft, 404)] {
        app.post("/api/bookings")
            .acting_as(&user)
            .json(json!({ "event_id": event.id, "card_id": card.id }))
            .await
            .assert_status(status)
            .assert_json_path("success", false);
    }

    app.assert_database_missing("bookings", json!({ "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_last_place_goes_to_only_one_user(app: Application) -> laravel::Result<()> {
    let event = open_event(1).await?;
    let (first, first_card) = customer().await?;
    let (second, second_card) = customer().await?;

    app.post("/api/bookings")
        .acting_as(&first)
        .json(json!({ "event_id": event.id, "card_id": first_card.id }))
        .await
        .assert_created();

    app.post("/api/bookings")
        .acting_as(&second)
        .json(json!({ "event_id": event.id, "card_id": second_card.id }))
        .await
        .assert_status(409);

    assert_eq!(Event::find_or_fail(event.id).await?.available_places, 0);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_booking_returns_its_place(app: Application) -> laravel::Result<()> {
    let event = open_event(10).await?;
    let (user, card) = customer().await?;

    let response = app
        .post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": card.id }))
        .await;
    let id = response.json()["data"]["id"].as_i64().unwrap();

    app.post(format!("/api/bookings/{id}/cancel"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.status", "cancelled");

    assert_eq!(Event::find_or_fail(event.id).await?.available_places, 10);

    app.post(format!("/api/bookings/{id}/cancel"))
        .acting_as(&user)
        .await
        .assert_status(409);

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": card.id }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn bookings_are_private_to_their_owner(app: Application) -> laravel::Result<()> {
    let booking = Booking::factory().confirmed().create().await?;
    let stranger = User::factory().create().await?;
    let owner = User::find_or_fail(booking.user_id).await?;

    app.get(format!("/api/bookings/{}", booking.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(format!("/api/bookings/{}/cancel", booking.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.get(format!("/api/bookings/{}", booking.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.get("/api/profile/bookings")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.id", booking.id);

    Ok(())
}

#[laravel::test]
async fn a_booking_for_a_completed_event_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let event = Event::factory().completed().create().await?;
    let booking = Booking::factory()
        .confirmed()
        .for_(Booking::event, &event)
        .create()
        .await?;
    let owner = User::find_or_fail(booking.user_id).await?;

    app.post(format!("/api/bookings/{}/cancel", booking.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    Ok(())
}

async fn confirmed_booking(code: &str) -> laravel::Result<Booking> {
    let booking = Booking::factory()
        .confirmed()
        .for_(Booking::event, Event::factory().published())
        .create()
        .await?;
    create!(PromoCode {
        booking: &booking,
        code: code
    })
    .await?;

    Ok(booking)
}

#[laravel::test]
async fn admins_verify_a_promo_code_and_confirm_attendance(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let booking = confirmed_booking("VG-TESTCODE01").await?;
    let participant = User::find_or_fail(booking.user_id).await?;

    app.post("/api/admin/promo-codes/verify")
        .acting_as(&admin)
        .json(json!({ "code": "vg-testcode01" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "data": {
                "valid": true,
                "booking": { "id": booking.id, "status": "confirmed", "participant": { "login": participant.login } },
            },
        }));

    app.post(format!("/api/admin/bookings/{}/attendance", booking.id))
        .acting_as(&admin)
        .json(json!({ "code": "VG-TESTCODE01" }))
        .await
        .assert_ok()
        .assert_json_path("data.status", "attended");

    let booking = Booking::find_or_fail(booking.id).await?;
    assert_eq!(booking.status, BookingStatus::Attended);
    assert!(booking.attended_at.is_some());
    assert!(
        PromoCode::first_where(PromoCode::booking_id.eq(booking.id))
            .await?
            .unwrap()
            .used_at
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn a_promo_code_cannot_be_used_twice(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let booking = confirmed_booking("VG-ONCEONLY01").await?;
    let url = format!("/api/admin/bookings/{}/attendance", booking.id);

    app.post(&url)
        .acting_as(&admin)
        .json(json!({ "code": "VG-ONCEONLY01" }))
        .await
        .assert_ok();
    app.post(&url)
        .acting_as(&admin)
        .json(json!({ "code": "VG-ONCEONLY01" }))
        .await
        .assert_status(409);

    app.post("/api/admin/promo-codes/verify")
        .acting_as(&admin)
        .json(json!({ "code": "VG-ONCEONLY01" }))
        .await
        .assert_json_path("data.valid", false);

    Ok(())
}

#[laravel::test]
async fn attendance_requires_the_bookings_own_code(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let booking = confirmed_booking("VG-RIGHTCODE1").await?;
    confirmed_booking("VG-OTHERCODE1").await?;

    app.post(format!("/api/admin/bookings/{}/attendance", booking.id))
        .acting_as(&admin)
        .json(json!({ "code": "VG-OTHERCODE1" }))
        .await
        .assert_invalid(&["code"]);

    app.post("/api/admin/promo-codes/verify")
        .acting_as(&admin)
        .json(json!({ "code": "VG-UNKNOWN" }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_list_bookings_payments_and_event_statistics(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let event = open_event(10).await?;
    let (user, card) = customer().await?;

    app.post("/api/bookings")
        .acting_as(&user)
        .json(json!({ "event_id": event.id, "card_id": card.id }))
        .await
        .assert_created();

    app.get(format!("/api/admin/bookings?event_id={}", event.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.participant.login", user.login.as_str());

    app.get("/api/admin/payments")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.is_real_transaction", false);

    app.get(format!("/api/admin/events/{}/statistics", event.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!({
            "data": { "capacity": 10, "available_places": 9, "booked_places": 1, "bookings": { "confirmed": 1 } },
        }));

    Ok(())
}
