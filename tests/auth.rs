use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_visitor_can_register_and_receives_a_token(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/api/auth/register")
        .json(json!({
            "login": "sommelier",
            "email": "Sommelier@Example.com",
            "password": "secret-password",
            "password_confirmation": "secret-password",
        }))
        .await;

    response
        .assert_created()
        .assert_json(json!({
            "success": true,
            "data": { "user": { "login": "sommelier", "email": "sommelier@example.com", "role": "user" }, "token_type": "Bearer" },
        }))
        .assert_json_missing_path("data.user.password");

    let token = response.json()["data"]["token"].as_str().unwrap().to_owned();

    app.get("/api/auth/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.login", "sommelier");

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_login_and_email_and_a_confirmed_password(
    app: Application,
) -> laravel::Result<()> {
    let taken = User::factory().create().await?;

    app.post("/api/auth/register")
        .json(json!({
            "login": taken.login,
            "email": taken.email,
            "password": "secret-password",
            "password_confirmation": "different",
        }))
        .await
        .assert_status(422)
        .assert_json_path("success", false)
        .assert_invalid(&["login", "email", "password"]);

    Ok(())
}

#[laravel::test]
async fn passwords_are_stored_hashed(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/register")
        .json(json!({
            "login": "hashed",
            "email": "hashed@example.com",
            "password": "secret-password",
            "password_confirmation": "secret-password",
        }))
        .await
        .assert_created();

    app.assert_database_missing(
        "users",
        json!({ "email": "hashed@example.com", "password": "secret-password" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_user_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;

    response.assert_ok().assert_json_path("success", true);

    let token = response.json()["data"]["token"].as_str().unwrap().to_owned();

    app.post("/api/auth/logout").token(&token).await.assert_ok();

    app.get("/api/auth/me")
        .token(&token)
        .await
        .assert_unauthorized()
        .assert_json_path("success", false);

    Ok(())
}

#[laravel::test]
async fn wrong_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "wrong-password" }))
        .await
        .assert_invalid(&["email"]);

    app.post("/api/auth/login")
        .json(json!({ "email": "nobody@example.com", "password": "password" }))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/api/auth/login")
            .json(json!({ "email": user.email, "password": "wrong-password" }))
            .await
            .assert_status(422);
    }

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(429)
        .assert_json_path("success", false);

    Ok(())
}

#[laravel::test]
async fn protected_routes_require_a_token(app: Application) -> laravel::Result<()> {
    app.get("/api/profile")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "success": false, "errors": {} }));

    app.get("/api/profile")
        .token("not-a-real-token")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn admin_routes_are_forbidden_to_regular_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/api/admin/bookings").acting_as(&user).await.assert_forbidden();
    app.get("/api/admin/bookings").acting_as(&admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn missing_records_do_not_reveal_internal_names(app: Application) -> laravel::Result<()> {
    app.get("/api/wines/424242")
        .await
        .assert_not_found()
        .assert_json(json!({ "success": false, "message": "The requested resource was not found.", "errors": {} }));

    Ok(())
}
