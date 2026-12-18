use app::models::{TastingReview, User, Wine};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalog_is_paginated(app: Application) -> laravel::Result<()> {
    Wine::factory().count(15).create().await?;

    app.get("/api/wines?per_page=10&page=2")
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "current_page": 2, "per_page": 10, "total": 15, "last_page": 2 }))
        .assert_json_count_at("data", 5);

    Ok(())
}

#[laravel::test]
async fn wines_can_be_searched_by_name_and_filtered_by_year(app: Application) -> laravel::Result<()> {
    Wine::factory()
        .named("Château Margaux")
        .from_year(2015)
        .create()
        .await?;
    Wine::factory()
        .named("Margaux Reserve")
        .from_year(2018)
        .create()
        .await?;
    Wine::factory().named("Rioja Crianza").from_year(2015).create().await?;

    app.get("/api/wines?search=margaux")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);

    app.get("/api/wines?search=margaux&year=2015")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.name", "Château Margaux");

    Ok(())
}

#[laravel::test]
async fn wines_can_be_sorted_by_name_or_rating(app: Application) -> laravel::Result<()> {
    let modest = Wine::factory().named("Alpha").create().await?;
    let best = Wine::factory().named("Beta").create().await?;
    Wine::factory().named("Gamma").create().await?;

    TastingReview::factory()
        .scored(2, 2, 2)
        .for_(TastingReview::wine, &modest)
        .create()
        .await?;
    TastingReview::factory()
        .scored(5, 5, 4)
        .for_(TastingReview::wine, &best)
        .create()
        .await?;

    app.get("/api/wines?sort=name&direction=desc")
        .await
        .assert_json_path("data.0.name", "Gamma");

    app.get("/api/wines?sort=rating")
        .await
        .assert_json_path("data.0.name", "Beta")
        .assert_json_path("data.1.name", "Alpha")
        .assert_json_path("data.2.name", "Gamma");

    Ok(())
}

#[laravel::test]
async fn a_wine_shows_ratings_computed_from_real_reviews(app: Application) -> laravel::Result<()> {
    let wine = Wine::factory().create().await?;

    TastingReview::factory()
        .scored(5, 4, 5)
        .for_(TastingReview::wine, &wine)
        .create()
        .await?;
    TastingReview::factory()
        .scored(3, 4, 3)
        .for_(TastingReview::wine, &wine)
        .create()
        .await?;

    app.get(format!("/api/wines/{}", wine.id))
        .await
        .assert_ok()
        .assert_json(json!({
            "data": {
                "id": wine.id,
                "rating": { "average": 4.0, "taste": 4.0, "aroma": 4.0, "color": 4.0, "reviews_count": 2 },
            },
        }));

    Ok(())
}

#[laravel::test]
async fn a_wine_without_reviews_has_no_rating(app: Application) -> laravel::Result<()> {
    let wine = Wine::factory().create().await?;

    app.get(format!("/api/wines/{}", wine.id))
        .await
        .assert_json(json!({ "data": { "rating": { "average": null, "reviews_count": 0 } } }));

    app.get("/api/wines/999999")
        .await
        .assert_not_found()
        .assert_json_path("success", false);

    Ok(())
}

#[laravel::test]
async fn admins_manage_the_catalog(app: Application) -> laravel::Result<()> {
    let _photos = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    let response = app
        .post("/api/admin/wines")
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("saperavi.png", 40, 80))
        .form([
            ("name", "Saperavi Reserve"),
            ("description", "Deep and spicy."),
            ("producer", "Kakheti Cellars"),
            ("country", "Georgia"),
            ("region", "Kakheti"),
            ("production_year", "2019"),
            ("wine_type", "Red"),
            ("grape_variety", "Saperavi"),
            ("alcohol_percentage", "13.5"),
        ])
        .await;

    response
        .assert_created()
        .assert_json_path("data.producer", "Kakheti Cellars")
        .assert_json_path("data.grape_variety", "Saperavi")
        .assert_json_path("data.alcohol_percentage", "13.5");

    let id = response.json()["data"]["id"].as_i64().unwrap();
    let photo = response.json()["data"]["image"].as_str().unwrap().to_owned();
    assert!(
        photo.contains("/wines/"),
        "the photo is stored on the public disk: {photo}"
    );

    // Without a new file the wine keeps its photo.
    app.put(format!("/api/admin/wines/{id}"))
        .acting_as(&admin)
        .form([
            ("name", "Saperavi Grand Reserve"),
            ("producer", "Kakheti Cellars"),
            ("country", "Georgia"),
            ("production_year", "2019"),
            ("wine_type", "Red"),
            ("grape_variety", "Saperavi"),
            ("alcohol_percentage", "14"),
        ])
        .await
        .assert_ok()
        .assert_json_path("data.name", "Saperavi Grand Reserve")
        .assert_json_path("data.image", photo.as_str());

    // A new file replaces it.
    app.put(format!("/api/admin/wines/{id}"))
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("saperavi-2.png", 40, 80))
        .form([
            ("name", "Saperavi Grand Reserve"),
            ("producer", "Kakheti Cellars"),
            ("country", "Georgia"),
            ("production_year", "2019"),
            ("wine_type", "Red"),
            ("grape_variety", "Saperavi"),
            ("alcohol_percentage", "14"),
        ])
        .await
        .assert_ok();

    app.delete(format!("/api/admin/wines/{id}"))
        .acting_as(&admin)
        .await
        .assert_no_content();
    app.assert_database_missing("wines", json!({ "id": id })).await;

    Ok(())
}

#[laravel::test]
async fn wine_input_is_validated(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/api/admin/wines")
        .acting_as(&admin)
        .json(json!({ "production_year": 1500, "alcohol_percentage": 120 }))
        .await
        .assert_invalid(&["name", "producer", "production_year", "alcohol_percentage", "wine_type"]);

    Ok(())
}

#[laravel::test]
async fn admins_see_a_wines_reviews(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let wine = Wine::factory().create().await?;
    create!(TastingReview::factory() { wine: &wine, comment: "Lovely finish" }).await?;

    app.get(format!("/api/admin/wines/{}/reviews", wine.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.comment", "Lovely finish")
        .assert_json_path("total", 1);

    Ok(())
}
