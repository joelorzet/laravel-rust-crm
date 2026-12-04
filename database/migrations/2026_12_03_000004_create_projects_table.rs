use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.string("status").length(20);
            table.timestamps();
            table.soft_deletes();

            table.index(["organization_id", "created_at"]);
        })
        .await?;

    // A soft-deleted project frees its name for a new one...
    tx.query(
        "CREATE UNIQUE INDEX projects_organization_name_unique ON projects (organization_id, name) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
