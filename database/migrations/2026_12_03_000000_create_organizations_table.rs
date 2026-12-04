use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("organization_members", |table| {
            table.id();
            table
                .foreign_uuid("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.string("role").length(20);
            table.timestamps();

            table.unique(["organization_id", "user_id"]);
        })
        .await
}
