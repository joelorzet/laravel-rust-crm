use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.big_integer("number");
            table.foreign_uuid("customer_id").references("customers");
            table.string("status").length(20);
            table.big_integer("total_cents");
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique(["organization_id", "number"]);
            table.index(["organization_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_uuid("order_id").references("orders").cascade_on_delete();
            table.foreign_uuid("product_id").references("products");
            table.string("product_name");
            table.big_integer("unit_price_cents");
            table.integer("quantity");
        })
        .await
}
