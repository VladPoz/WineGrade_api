use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Time;

use crate::actions::catalog;
use crate::actions::events::{self, ProgramItem, ProgramWine};
use crate::models::{Booking, BookingStatus, Event, EventPlan, PromoCode, Role, TastingReview, User, UserCard, Wine};

/// Demo data: an admin, a guest with a test card, a small catalog, and events in every state.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User {
        role: Role::Admin,
        login: "admin",
        email: "admin@vinograde.test",
        password: "password",
    })
    .await?;

    let guest = create!(User {
        login: "guest",
        email: "guest@vinograde.test",
        password: "password",
    })
    .await?;

    create!(UserCard {
        user: &guest,
        holder_name: "Demo Guest",
        brand: "visa",
        last_four: "4242",
        exp_month: 12_i16,
        exp_year: 2030_i16,
    })
    .await?;

    let wines = catalog().await?;

    let basic = plan("Basic").await?;
    let standard = plan("Standard").await?;

    let upcoming = event(&basic, "Знакомство с белыми винами", 14, &wines[0..3]).await?;
    events::publish(upcoming).await?;

    let tasting = event(&standard, "Красные вина Кавказа", 21, &wines[3..8]).await?;
    events::publish(tasting).await?;

    event(&basic, "Игристые вина (черновик)", 30, &wines[8..10]).await?;

    held_event(&guest, &basic, &wines[0..3]).await
}

async fn catalog() -> laravel::Result<Vec<Wine>> {
    let entries = [
        (
            "Альбариньо Атлантико",
            "Bodega Costa Verde",
            "Spain",
            "Rías Baixas",
            2022,
            "White",
            "Albariño",
            "12.5",
            "Свежее белое из Галисии с цитрусовыми, персиком и выраженной солоноватой минеральностью. Высокая кислотность делает его идеальным спутником морепродуктов и лёгких закусок.",
        ),
        (
            "Шардоне Резерв",
            "Domaine des Collines",
            "France",
            "Bourgogne",
            2020,
            "White",
            "Chardonnay",
            "13.0",
            "Полнотелое бургундское белое с нотами спелого яблока, сливочного масла и тостов после выдержки в дубе. Кремовая текстура и долгое, мягкое послевкусие.",
        ),
        (
            "Совиньон Блан Мальборо",
            "Southern Bay Estate",
            "New Zealand",
            "Marlborough",
            2023,
            "White",
            "Sauvignon Blanc",
            "12.0",
            "Яркое и сочное вино с травянистыми оттенками, крыжовником и маракуйей. Бодрая кислотность и свежесть делают его отличным аперитивом.",
        ),
        (
            "Саперави Кахети",
            "Alazani Valley Cellars",
            "Georgia",
            "Kakheti",
            2019,
            "Red",
            "Saperavi",
            "13.5",
            "Сухое красное из сорта Саперави с насыщенным тёмным цветом. В аромате ежевика, слива и специи, в структуре — плотные танины и свежая кислотность.",
        ),
        (
            "Кинзмараули",
            "Alazani Valley Cellars",
            "Georgia",
            "Kakheti",
            2021,
            "Red",
            "Saperavi",
            "11.5",
            "Полусладкое красное из Кахетии, знаменитое своей мягкостью. Аромат вишни, ежевики и сливы, бархатистые танины и гармоничная сладость без приторности.",
        ),
        (
            "Красностоп Золотовский",
            "Донская Долина",
            "Russia",
            "Дон",
            2018,
            "Red",
            "Krasnostop",
            "13.0",
            "Среднетелое красное из донского сорта Красностоп Золотовский. Вишня, красные ягоды и лёгкие пряные ноты, мягкие танины и приятная округлость.",
        ),
        (
            "Каберне Фран Резерв",
            "Крымские Холмы",
            "Russia",
            "Крым",
            2020,
            "Red",
            "Cabernet Franc",
            "13.5",
            "Крымское красное с травянистыми нотами, малиной и фиалкой. Средние танины, изящная структура и выраженная свежесть, характерные для Каберне Фран.",
        ),
        (
            "Темпранильо Крианса",
            "Bodega Sierra Alta",
            "Spain",
            "Rioja",
            2019,
            "Red",
            "Tempranillo",
            "14.0",
            "Классическая риоха из Темпранильо с выдержкой в дубе. Вишня, ваниль, кожа и табачные оттенки, уверенные танины и долгое послевкусие.",
        ),
        (
            "Брют Блан де Блан",
            "Maison Perle",
            "France",
            "Champagne",
            2016,
            "Sparkling",
            "Chardonnay",
            "12.0",
            "Игристое из шампанского региона, приготовленное только из Шардоне. Мелкое и стойкое перлаж, ароматы бриоши, цитрусовых и миндаля, тонкий и сухой вкус.",
        ),
        (
            "Просекко Экстра Драй",
            "Colline d'Oro",
            "Italy",
            "Veneto",
            2023,
            "Sparkling",
            "Glera",
            "11.0",
            "Лёгкое игристое из Венето с ароматами зелёного яблока, груши и белых цветов. Мягкие пузырьки и умеренная сладость делают его простым и приятным для любого случая.",
        ),
        (
            "Розе Прованс",
            "Château Lavande",
            "France",
            "Provence",
            2023,
            "Rosé",
            "Grenache",
            "12.5",
            "Нежно-розовое сухое вино с ароматами клубники, цитрусовых и белого персика. Освежающая кислотность и лёгкость — идеальный выбор для летних вечеров.",
        ),
        (
            "Рислинг Шпетлезе",
            "Weingut Steinhang",
            "Germany",
            "Mosel",
            2021,
            "White",
            "Riesling",
            "8.5",
            "Немецкий Рислинг с лёгкой сладостью и яркой кислотностью. Аромат персика, абрикоса, мёда и лайма, невысокий градус и изящная минеральная нота.",
        ),
    ];

    let mut wines = Vec::with_capacity(entries.len());

    for (name, producer, country, region, year, wine_type, grape, alcohol, description) in entries {
        let references = catalog::references(producer, wine_type, grape).await?;

        wines.push(
            create!(Wine {
                name: name,
                description: description,
                winery: &references.winery,
                country: country,
                region: region,
                production_year: year as i16,
                wine_type: &references.wine_type,
                grape_variety: &references.grape_variety,
                alcohol_percentage: alcohol
                    .parse::<Decimal>()
                    .map_err(|error| laravel::Error::msg(error.to_string()))?,
                image: image_url(name).await?,
            })
            .await?,
        );
    }

    Ok(wines)
}

/// The bottle photo served from the `public` disk; wines without one are drawn as a placeholder.
async fn image_url(wine: &str) -> laravel::Result<Option<String>> {
    let file = match wine {
        "Альбариньо Атлантико" => "wine_PNG9462.webp",
        "Шардоне Резерв" => "wine_PNG9461.webp",
        "Совиньон Блан Мальборо" => "wine_PNG9467.webp",
        "Саперави Кахети" => "wine_PNG9464.webp",
        "Кинзмараули" => "wine_PNG99057.webp",
        "Красностоп Золотовский" => "wine_PNG9473.webp",
        "Каберне Фран Резерв" => "wine_PNG99054.webp",
        "Темпранильо Крианса" => "wine_PNG9465.webp",
        "Брют Блан де Блан" => "wine_PNG9482.webp",
        "Рислинг Шпетлезе" => "wine_PNG9467.webp",
        "Просекко Экстра Драй" => "d19247.webp",
        "Розе Прованс" => "d21258.webp",
        _ => return Ok(None),
    };

    Ok(Some(laravel::storage::disk("public")?.url(&format!("wines/{file}")).await?))
}

async fn plan(name: &str) -> laravel::Result<EventPlan> {
    EventPlan::first_where(EventPlan::name.eq(name)).await?.or_abort(404)
}

async fn event(plan: &EventPlan, name: &str, in_days: i64, wines: &[Wine]) -> laravel::Result<Event> {
    let start = Time::constant(19, 0, 0, 0);
    let end = start.checked_add(i64::from(plan.duration_minutes).minutes())?;

    let event = create!(Event {
        plan: plan,
        name: name,
        description: format!("Дегустация по тарифу {}. {}", plan.name, plan.program),
        location: "VinoGrade Loft",
        address: "Москва, ул. Пятницкая, 10",
        event_date: laravel::time::today().checked_add(in_days.days())?,
        start_time: start,
        end_time: end,
        duration: plan.duration_minutes,
        capacity: 20,
        available_places: 20,
    })
    .await?;

    let program: Vec<ProgramWine> = wines
        .iter()
        .map(|wine| ProgramWine {
            wine_id: wine.id,
            note: Some(format!("{} — обратите внимание на послевкусие.", wine.name)),
        })
        .collect();

    let schedule = [
        (start, "Приветствие и знакомство с программой"),
        (start.checked_add(15.minutes())?, "Дегустация"),
        (end.checked_sub(10.minutes())?, "Оценка вин по QR-кодам"),
    ]
    .map(|(starts_at, title)| ProgramItem {
        starts_at,
        title: title.to_owned(),
        description: None,
    });

    events::sync_program(&event, &program, &schedule).await?;

    Ok(event)
}

/// An event that already took place, where the guest attended and reviewed every wine.
async fn held_event(guest: &User, plan: &EventPlan, wines: &[Wine]) -> laravel::Result<()> {
    let held = event(plan, "Белые вина: итоги вечера", 0, wines).await?;
    let held = events::publish(held).await?;
    let mut held = events::complete(held).await?;

    update!(held { available_places -= 1 }).await?;

    let booking = create!(Booking {
        user: guest,
        event: &held,
        status: BookingStatus::Attended,
        amount: &plan.price,
        confirmed_at: laravel::now(),
        attended_at: laravel::now(),
    })
    .await?;

    create!(PromoCode {
        booking: &booking,
        code: "VG-DEMOGUEST1",
        used_at: laravel::now(),
    })
    .await?;

    for (wine, (taste, aroma, color)) in wines.iter().zip([(5, 4, 5), (4, 4, 3), (5, 5, 4)]) {
        create!(TastingReview {
            user: guest,
            event: &held,
            wine: wine,
            taste: taste,
            aroma: aroma,
            color: color,
            overall_score: TastingReview::overall(taste, aroma, color),
            comment: "Отличный баланс и долгое послевкусие.",
        })
        .await?;
    }

    Ok(())
}
