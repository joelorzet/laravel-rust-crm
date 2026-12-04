use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.string("name");
            table.string("sku").length(64);
            table.text("description").nullable();
            table.big_integer("price_cents");
            table.string("status").length(20);
            table.timestamps();

            table.unique(["organization_id", "sku"]);
        })
        .await
}
