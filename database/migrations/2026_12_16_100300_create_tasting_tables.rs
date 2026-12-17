use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("event_qr_codes", |table| {
            table.id();
            table.foreign_id("event_id").unique().constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("wine_qr_codes", |table| {
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.foreign_id("wine_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.timestamps();

            table.unique(["event_id", "wine_id"]);
        })
        .await?;

    tx.schema()
        .create("tasting_reviews", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.foreign_id("wine_id").constrained().cascade_on_delete();
            table.small_integer("taste");
            table.small_integer("aroma");
            table.small_integer("color");
            table.decimal("overall_score", 3, 2);
            table.text("comment").nullable();
            table.timestamps();

            table.unique(["user_id", "event_id", "wine_id"]);
            table.index(["wine_id"]);
            table.check("tasting_reviews_taste_check", col("taste").between(1, 5));
            table.check("tasting_reviews_aroma_check", col("aroma").between(1, 5));
            table.check("tasting_reviews_color_check", col("color").between(1, 5));
        })
        .await
}
