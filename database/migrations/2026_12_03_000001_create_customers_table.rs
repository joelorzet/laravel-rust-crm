use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").length(50).nullable();
            table.string("company").nullable();
            table.string("status").length(20);
            table.text("notes").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["organization_id", "created_at"]);
        })
        .await
}
