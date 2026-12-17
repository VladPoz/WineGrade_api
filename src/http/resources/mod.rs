//! JSON shapes the API returns, built from models so responses never expose raw columns by accident.

mod bookings;
mod events;
mod reviews;
mod users;
mod wines;

pub use bookings::{BookingResource, CardResource, PaymentResource, PromoCodeCheck};
pub use events::{EventDetail, EventResource, EventWineResource, PlanResource, QrCodeResource, ScheduleResource};
pub use reviews::{ReviewResource, Statistics};
pub use users::UserResource;
pub use wines::{RatingResource, WineResource};

/// Notice attached to everything payment-related: VinoGrade never moves real money.
pub const DEMO_PAYMENT_NOTICE: &str = "Demo mode: this is a simulated payment, no real transaction was made.";

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
