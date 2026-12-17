use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.string("name").length(32).primary();
            table.string("title").length(100);
            table.timestamps();
        })
        .await?;

    tx.query(
        "INSERT INTO roles (name, title, created_at, updated_at) VALUES
            ('user', 'Пользователь', now(), now()),
            ('admin', 'Администратор', now(), now())",
    )
    .statement()
    .await?;

    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("role").length(32).default("user");
            table.string("login").length(50).unique();
            table.string("email").unique();
            table.string("password");
            table.remember_token();
            table.timestamps();

            table.foreign(["role"]).references("roles", ["name"]).restrict_on_delete();
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
