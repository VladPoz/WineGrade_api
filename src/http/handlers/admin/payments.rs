use laravel::prelude::*;

use crate::http::api::{self, Page};
use crate::http::resources::PaymentResource;
use crate::models::{Payment, PaymentStatus};

#[laravel::query]
pub struct PaymentFilters {
    pub status: Option<PaymentStatus>,
    #[default = 20]
    #[validate(between(1, 100))]
    pub per_page: u64,
}

/// The log of simulated payments. None of them moved real money.
pub async fn index(Query(filters): Query<PaymentFilters>) -> laravel::Result<Page<PaymentResource>> {
    let payments = Payment::query()
        .with(Payment::user_card)
        .when_some(filters.status, |query, status| query.filter(Payment::status.eq(status)))
        .order_by(Payment::created_at.desc())
        .order_by(Payment::id.desc())
        .paginate(filters.per_page)
        .await?;

    Ok(api::page(
        payments.map(|payment| PaymentResource::from(&payment)),
        "Demo payments only: no real transactions.",
    ))
}
