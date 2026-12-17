use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::api::{self, Success};
use crate::http::resources::CardResource;
use crate::models::{CardScenario, User, UserCard};

/// Only these well-known test numbers are accepted, so a real card can never end up in the system.
const TEST_CARDS: [(&str, &str, CardScenario); 4] = [
    ("4242424242424242", "visa", CardScenario::Approve),
    ("5555555555554444", "mastercard", CardScenario::Approve),
    ("2200000000000004", "mir", CardScenario::Approve),
    ("4000000000000002", "visa", CardScenario::Decline),
];

#[laravel::input]
#[validate(authenticated)]
pub struct NewCard {
    #[validate(required, regex(r"^[0-9 ]{12,23}$"))]
    pub number: String,
    #[validate(required, min_length(2), max_length(100))]
    pub holder_name: String,
    #[validate(required, between(1, 12))]
    pub exp_month: i16,
    #[validate(required, between(2000, 2100))]
    pub exp_year: i16,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Success<Vec<CardResource>>> {
    let cards = UserCard::query()
        .filter(UserCard::user_id.eq(user.id))
        .order_by(UserCard::id.asc())
        .get()
        .await?;

    Ok(api::ok(
        cards.iter().map(CardResource::from).collect(),
        "Request completed successfully.",
    ))
}

/// Stores a demo card: the full number is checked against the test list and then discarded,
/// keeping only its brand and last four digits. A CVV is never asked for.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<NewCard>,
) -> laravel::Result<Success<CardResource>> {
    let number: String = form.number.chars().filter(char::is_ascii_digit).collect();

    let Some((_, brand, scenario)) = TEST_CARDS.iter().find(|(test, ..)| *test == number) else {
        invalid!(number => "Only demo test card numbers are accepted, such as 4242 4242 4242 4242.");
    };

    let today = laravel::time::today();
    if (form.exp_year, form.exp_month) < (today.year(), i16::from(today.month())) {
        invalid!(exp_month => "The card has expired.");
    }

    let card = create!(UserCard {
        user: &user,
        holder_name: form.holder_name.trim(),
        brand: *brand,
        last_four: &number[number.len() - 4..],
        exp_month: form.exp_month,
        exp_year: form.exp_year,
        scenario: *scenario,
    })
    .await?;

    Ok(api::created(CardResource::from(&card), "The demo card was added."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    user_card: UserCard,
) -> laravel::Result<Success<Option<()>>> {
    if user_card.user_id != user.id {
        laravel::abort!(404);
    }

    user_card.delete().await?;

    Ok(api::ok(None, "The demo card was removed."))
}
