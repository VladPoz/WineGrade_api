use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("event_plans", |table| {
            table.id();
            table.string("name").length(100).unique();
            table.small_integer("wine_count");
            table.small_integer("duration_minutes");
            table.text("program");
            table.decimal("price", 10, 2);
            table.timestamps();

            table.check("event_plans_wine_count_check", col("wine_count").gt(0));
            table.check("event_plans_duration_check", col("duration_minutes").gt(0));
            table.check("event_plans_price_check", col("price").ge(0));
        })
        .await?;

    tx.query(
        "INSERT INTO event_plans (name, wine_count, duration_minutes, program, price, created_at, updated_at) VALUES
            ('Basic', 3, 60, 'Базовая программа: знакомство с тремя винами и основами дегустации.', 15000.00, now(), now()),
            ('Standard', 5, 90, 'Расширенная программа: пять вин, история регионов и сочетания с закусками.', 25000.00, now(), now()),
            ('Premium', 8, 120, 'Полная программа: восемь вин, вертикальная дегустация и работа с сомелье.', 55000.00, now(), now())",
    )
    .statement()
    .await?;

    tx.schema()
        .create("events", |table| {
            table.id();
            table.foreign_id("plan_id").references("event_plans").restrict_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.string("location");
            table.string("address");
            table.date("event_date");
            table.time("start_time");
            table.time("end_time");
            table.small_integer("duration");
            table.integer("capacity");
            table.integer("available_places");
            table
                .enumeration("status", ["draft", "published", "completed", "cancelled"])
                .default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();

            table.index(["status", "event_date"]);
            table.check("events_capacity_check", col("capacity").gt(0));
            table.check(
                "events_available_places_check",
                col("available_places").ge(0) & col("available_places").le(col("capacity")),
            );
        })
        .await?;

    tx.schema()
        .create("event_wines", |table| {
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.foreign_id("wine_id").constrained().restrict_on_delete();
            table.small_integer("position").default(0);
            table.text("note").nullable();
            table.timestamps();

            table.unique(["event_id", "wine_id"]);
        })
        .await?;

    tx.schema()
        .create("event_schedules", |table| {
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.time("starts_at");
            table.string("title");
            table.text("description").nullable();
            table.timestamps();

            table.index(["event_id", "starts_at"]);
        })
        .await
}
