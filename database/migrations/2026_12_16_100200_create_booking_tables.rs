use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_cards", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("holder_name");
            table.string("brand").length(20);
            table.char("last_four").length(4);
            table.small_integer("exp_month");
            table.small_integer("exp_year");
            table.enumeration("scenario", ["approve", "decline"]).default("approve");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table
                .enumeration("status", ["pending", "confirmed", "cancelled", "attended"])
                .default("pending");
            table.decimal("amount", 10, 2);
            table.timestamp("confirmed_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamp("attended_at").nullable();
            table.timestamps();

            table.index(["event_id", "status"]);
        })
        .await?;

    // Only one active booking per user and event, while cancelled bookings may repeat...
    tx.query(
        "CREATE UNIQUE INDEX bookings_active_user_event_unique ON bookings (user_id, event_id) WHERE status <> 'cancelled'",
    )
    .statement()
    .await?;

    tx.schema()
        .create("promo_codes", |table| {
            table.id();
            table.foreign_id("booking_id").unique().constrained().cascade_on_delete();
            table.string("code").length(32).unique();
            table.timestamp("used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("payments", |table| {
            table.id();
            table.foreign_id("booking_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("user_card_id").nullable().references("user_cards").null_on_delete();
            table.decimal("amount", 10, 2);
            table.char("currency").length(3).default("KZT");
            table.enumeration("status", ["simulated", "failed"]);
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await
}
