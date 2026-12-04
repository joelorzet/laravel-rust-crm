use laravel::testing::prelude::*;

use crate::common::domain::role::Role;
use crate::common::test_support::Tenant;

#[laravel::test]
async fn an_admin_adds_a_product_priced_in_cents(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let admin = acme.member(Role::Admin).await?;

    app.post(acme.path("/products"))
        .acting_as(&admin)
        .form([
            ("name", "Widget"),
            ("sku", "wid-001"),
            ("price", "19.99"),
            ("active", "true"),
        ])
        .await
        .assert_redirect_to(acme.path("/products"));

    app.get(acme.path("/products"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("products.0.sku", "WID-001")
        .equals("products.0.priceCents", 1999)
        .equals("products.0.status", "draft")
        .equals("products.0.nextStatuses", json!(["active"]));

    Ok(())
}

#[laravel::test]
async fn members_cannot_change_the_catalog(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let member = acme.member(Role::Member).await?;

    app.post(acme.path("/products"))
        .acting_as(&member)
        .form([("name", "Widget"), ("sku", "WID"), ("price", "1")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_sku_is_unique_inside_an_organization(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let globex = Tenant::create("Globex").await?;
    let form = [("name", "Widget"), ("sku", "WID-1"), ("price", "5")];

    app.post(acme.path("/products"))
        .acting_as(&acme.owner)
        .form(form)
        .await
        .assert_redirect();

    app.post(acme.path("/products"))
        .acting_as(&acme.owner)
        .from(&acme.path("/products"))
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["sku"]);

    app.post(globex.path("/products"))
        .acting_as(&globex.owner)
        .form(form)
        .await
        .assert_redirect_to(globex.path("/products"));

    Ok(())
}

#[laravel::test]
async fn a_product_goes_on_sale_and_retires_but_never_back_to_draft(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let products = acme.path("/products");

    app.post(&products)
        .acting_as(&acme.owner)
        .form([("name", "Widget"), ("sku", "WID"), ("price", "5")])
        .await
        .assert_redirect();

    let id: String = laravel::db::table("products").value("id").await?.unwrap_or_default();
    let status = acme.path(&format!("/products/{id}/status"));

    for next in ["active", "archived"] {
        app.put(&status)
            .acting_as(&acme.owner)
            .from(&products)
            .form([("status", next)])
            .await
            .assert_redirect_to(products.as_str());
    }

    app.put(&status)
        .acting_as(&acme.owner)
        .from(&products)
        .form([("status", "draft")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    app.assert_database_has("products", json!({ "sku": "WID", "status": "archived" }))
        .await;

    Ok(())
}
