use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::admin;
use crate::http::handlers::{auth, bookings, events, plans, profile, tasting, wines};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.prefix("/auth").group(|route| {
        route
            .post("/register", auth::registrations::store)
            .middleware(Throttle::per_minute(10));
        route.post("/login", auth::sessions::store);

        route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
            route.post("/logout", auth::sessions::destroy);
            route.get("/me", auth::current_user::show);
        });
    });

    route.get("/wines", wines::index);
    route.get("/wines/{id}", wines::show);

    route.get("/plans", plans::index);

    route.get("/events", events::index);
    route.get("/events/scan/{token}", events::scans::show);
    route.get("/events/{id}", events::show);
    route.get("/events/{id}/wines", events::wines::index);
    route.get("/events/{id}/schedule", events::schedule::index);
    route.get("/events/{id}/qr", events::qr_code::show);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.prefix("/profile").group(|route| {
            route.get("/", profile::show);
            route.get("/statistics", profile::statistics::show);
            route.get("/favorites", profile::favorites::index);
            route.post("/favorites/{wine}", profile::favorites::store);
            route.delete("/favorites/{wine}", profile::favorites::destroy);
            route.get("/cards", profile::cards::index);
            route.post("/cards", profile::cards::store);
            route.delete("/cards/{user_card}", profile::cards::destroy);
            route.get("/bookings", profile::bookings::index);
        });

        route
            .post("/bookings", bookings::store)
            .middleware(Throttle::per_minute(20));
        route.get("/bookings/{booking}", bookings::show);
        route.post("/bookings/{booking}/cancel", bookings::cancellations::store);

        route.get("/tasting/scan/{token}", tasting::scans::show);
        route.get("/tasting/{token}/review", tasting::reviews::show);
        route
            .post("/tasting/{token}/review", tasting::reviews::store)
            .middleware(Throttle::per_minute(30));

        route
            .get("/events/{event}/wines/{wine}/qr", admin::wine_qr_codes::show)
            .middleware(ensure_admin);

        route.prefix("/admin").middleware(ensure_admin).group(|route| {
            route.post("/wines", admin::wines::store);
            route.put("/wines/{wine}", admin::wines::update);
            route.delete("/wines/{wine}", admin::wines::destroy);
            route.get("/wines/{wine}/reviews", admin::wine_reviews::index);

            route.get("/plans", admin::plans::index);
            route.post("/plans", admin::plans::store);
            route.put("/plans/{event_plan}", admin::plans::update);

            route.get("/events", admin::events::index);
            route.post("/events", admin::events::store);
            route.get("/events/{event}", admin::events::show);
            route.put("/events/{event}", admin::events::update);
            route.delete("/events/{event}", admin::events::destroy);
            route.post("/events/{event}/publish", admin::event_publications::store);
            route.post("/events/{event}/complete", admin::event_completions::store);
            route.post("/events/{event}/cancel", admin::event_cancellations::store);
            route.get("/events/{event}/statistics", admin::event_statistics::show);

            route.get("/bookings", admin::bookings::index);
            route.post("/bookings/{booking}/attendance", admin::attendances::store);
            route.post("/promo-codes/verify", admin::promo_code_verifications::store);

            route.get("/payments", admin::payments::index);
        });
    });
}
