use app::models::{Booking, Event, Favorite, TastingReview, User, UserCard, Wine};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_shows_favorites_and_statistics(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wine = Wine::factory().named("Favorite Red").create().await?;
    let event = Event::factory().completed().create().await?;

    create!(Favorite {
        user: &user,
        wine: &wine
    })
    .await?;
    Booking::factory()
        .attended()
        .for_(Booking::user, &user)
        .for_(Booking::event, &event)
        .create()
        .await?;
    TastingReview::factory()
        .scored(5, 4, 5)
        .for_(TastingReview::user, &user)
        .create()
        .await?;
    TastingReview::factory()
        .scored(3, 3, 3)
        .for_(TastingReview::user, &user)
        .create()
        .await?;

    app.get("/api/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": {
                "login": user.login,
                "favorites": [{ "name": "Favorite Red" }],
                "statistics": { "attended_events": 1, "reviewed_wines": 2, "average_score": 3.84 },
            },
        }));

    app.get("/api/profile/statistics")
        .acting_as(&user)
        .await
        .assert_json(json!({ "data": { "attended_events": 1, "reviewed_wines": 2, "average_score": 3.84 } }));

    Ok(())
}

#[laravel::test]
async fn a_new_user_has_empty_statistics(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/profile/statistics")
        .acting_as(&user)
        .await
        .assert_json(json!({ "data": { "attended_events": 0, "reviewed_wines": 0, "average_score": null } }));

    Ok(())
}

#[laravel::test]
async fn favorites_can_be_added_listed_and_removed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wine = Wine::factory().create().await?;
    let url = format!("/api/profile/favorites/{}", wine.id);

    app.post(&url).acting_as(&user).await.assert_created();
    app.post(&url).acting_as(&user).await.assert_created();

    app.get("/api/profile/favorites")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", wine.id);

    app.delete(&url).acting_as(&user).await.assert_ok();
    app.assert_database_missing("favorites", json!({ "user_id": user.id, "wine_id": wine.id }))
        .await;

    app.post("/api/profile/favorites/999999")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_demo_card_keeps_only_its_last_four_digits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile/cards")
        .acting_as(&user)
        .json(json!({ "number": "4242 4242 4242 4242", "holder_name": "Anna Petrova", "exp_month": 12, "exp_year": 2030 }))
        .await
        .assert_created()
        .assert_json(json!({
            "data": { "brand": "visa", "last_four": "4242", "masked_number": "•••• •••• •••• 4242", "is_test_card": true },
        }))
        .assert_json_missing_path("data.number");

    app.assert_database_has(
        "user_cards",
        json!({ "user_id": user.id, "last_four": "4242", "scenario": "approve" }),
    )
    .await;
    app.assert_database_missing("user_cards", json!({ "last_four": "4242424242424242" }))
        .await;

    app.get("/api/profile/cards")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1);

    Ok(())
}

#[laravel::test]
async fn only_test_card_numbers_are_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile/cards")
        .acting_as(&user)
        .json(json!({ "number": "4111 1111 1111 1112", "holder_name": "Anna", "exp_month": 12, "exp_year": 2030 }))
        .await
        .assert_invalid(&["number"]);

    app.post("/api/profile/cards")
        .acting_as(&user)
        .json(json!({ "number": "4242424242424242", "holder_name": "Anna", "exp_month": 1, "exp_year": 2020 }))
        .await
        .assert_invalid(&["exp_month"]);

    Ok(())
}

#[laravel::test]
async fn users_delete_only_their_own_cards(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let card = UserCard::factory().for_(UserCard::user, &user).create().await?;
    let stranger = User::factory().create().await?;

    app.delete(format!("/api/profile/cards/{}", card.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.delete(format!("/api/profile/cards/{}", card.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.assert_database_missing("user_cards", json!({ "id": card.id }))
        .await;

    Ok(())
}
