use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wineries", |table| {
            table.id();
            table.string("name").unique();
            table.string("country").length(100).nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("wine_types", |table| {
            table.id();
            table.string("name").length(100).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("grape_varieties", |table| {
            table.id();
            table.string("name").length(100).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("wines", |table| {
            table.id();
            table.string("name").index();
            table.text("description").nullable();
            table.foreign_id("winery_id").constrained().restrict_on_delete();
            table.string("country").length(100);
            table.string("region").length(100).nullable();
            table.small_integer("production_year").index();
            table.foreign_id("wine_type_id").constrained().restrict_on_delete();
            table.foreign_id("grape_variety_id").constrained().restrict_on_delete();
            table.decimal("alcohol_percentage", 4, 1);
            table.string("image").length(2048).nullable();
            table.timestamps();

            table.check(
                "wines_alcohol_percentage_check",
                col("alcohol_percentage").between(0, 100),
            );
        })
        .await?;

    tx.schema()
        .create("favorites", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("wine_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "wine_id"]);
        })
        .await
}
