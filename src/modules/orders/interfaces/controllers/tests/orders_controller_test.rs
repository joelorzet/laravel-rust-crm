use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::role::Role;
use crate::common::test_support::Tenant;
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::domain::product::Product;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::domain::product_status::ProductStatus;

#[derive(Default)]
struct RecordedEvents(Mutex<Vec<String>>);

#[async_trait]
impl EventPublisher for RecordedEvents {
    async fn publish(&self, topic: &str, _payload: Value) -> Result<(), Failure> {
        self.0.lock().unwrap().push(topic.to_owned());

        Ok(())
    }
}

async fn customer(tenant: &Tenant) -> laravel::Result<Customer> {
    let customers = laravel::resolve::<CustomersService>().await?;
    let details = CustomerDetails {
        name: "Ada Lovelace".into(),
        ..Default::default()
    };

    Ok(customers
        .create(&tenant.owner_actor(), details, CustomerStatus::Active)
        .await?)
}

/// A product on sale, or, when `on_sale` is false, one still in draft that nobody can order.
async fn product(tenant: &Tenant, sku: &str, price_cents: i64, on_sale: bool) -> laravel::Result<Product> {
    let products = laravel::resolve::<ProductsService>().await?;
    let details = ProductDetails {
        name: format!("Product {sku}"),
        sku: sku.into(),
        description: None,
        price_cents,
    };
    let product = products.create(&tenant.owner_actor(), details).await?;

    if !on_sale {
        return Ok(product);
    }

    Ok(products
        .change_status(&tenant.owner_actor(), product.id(), ProductStatus::Active)
        .await?)
}

fn order_form(customer: &Customer, lines: &[(&Product, u32)]) -> Value {
    json!({
        "customer_id": customer.id(),
        "items": lines
            .iter()
            .map(|(product, quantity)| json!({ "product_id": product.id(), "quantity": quantity }))
            .collect::<Vec<_>>(),
    })
}

#[laravel::test]
async fn an_order_copies_prices_and_adds_them_up(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let member = acme.member(Role::Member).await?;
    let ada = customer(&acme).await?;
    let widget = product(&acme, "WID", 1_500, true).await?;
    let gadget = product(&acme, "GAD", 250, true).await?;

    app.post(acme.path("/orders"))
        .acting_as(&member)
        .json(order_form(&ada, &[(&widget, 2), (&gadget, 3)]))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Orders/Show")
        .equals("order.number", 1001)
        .equals("order.customerName", "Ada Lovelace")
        .equals("order.status", "draft")
        .equals("order.totalCents", 3_750)
        .has_count("order.items", 2)
        .equals("order.items.0.unitPriceCents", 1_500)
        .equals("order.nextStatuses", json!(["placed", "cancelled"]));

    app.assert_database_has("orders", json!({ "number": 1001, "total_cents": 3_750 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_draft_product_or_another_tenants_customer_is_refused(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let globex = Tenant::create("Globex").await?;
    let ada = customer(&acme).await?;
    let stranger = customer(&globex).await?;
    let unreleased = product(&acme, "NEW", 100, false).await?;
    let widget = product(&acme, "WID", 100, true).await?;

    for form in [
        order_form(&ada, &[(&unreleased, 1)]),
        order_form(&stranger, &[(&widget, 1)]),
    ] {
        app.post(acme.path("/orders"))
            .acting_as(&acme.owner)
            .from(&acme.path("/orders/create"))
            .json(form)
            .await
            .assert_status(422);
    }

    app.assert_database_empty("orders").await;

    Ok(())
}

#[laravel::test]
async fn an_order_moves_through_its_lifecycle_and_announces_it(app: Application) -> laravel::Result<()> {
    let events = Arc::new(RecordedEvents::default());
    app.swap_as(Arc::clone(&events) as Arc<dyn EventPublisher>);

    let acme = Tenant::create("Acme").await?;
    let ada = customer(&acme).await?;
    let widget = product(&acme, "WID", 100, true).await?;

    app.post(acme.path("/orders"))
        .acting_as(&acme.owner)
        .json(order_form(&ada, &[(&widget, 1)]))
        .await
        .assert_redirect();

    let order_id: String = laravel::db::table("orders").value("id").await?.unwrap_or_default();
    let status_path = acme.path(&format!("/orders/{order_id}/status"));

    for status in ["placed", "paid", "fulfilled"] {
        app.put(&status_path)
            .acting_as(&acme.owner)
            .form([("status", status)])
            .await
            .assert_redirect();
    }

    app.put(&status_path)
        .acting_as(&acme.owner)
        .from(&acme.path(&format!("/orders/{order_id}")))
        .form([("status", "cancelled")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    assert_eq!(
        *events.0.lock().unwrap(),
        ["order.placed", "order.paid", "order.fulfilled"]
    );

    app.get(acme.path(""))
        .acting_as(&acme.owner)
        .await
        .assert_inertia()
        .equals("stats.revenueTotalCents", 100)
        .equals("stats.openOrders", 0)
        .has_count("recentOrders", 1);

    Ok(())
}

#[laravel::test]
async fn a_viewer_cannot_take_orders(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let viewer = acme.member(Role::Viewer).await?;
    let ada = customer(&acme).await?;
    let widget = product(&acme, "WID", 100, true).await?;

    app.post(acme.path("/orders"))
        .acting_as(&viewer)
        .json(order_form(&ada, &[(&widget, 1)]))
        .await
        .assert_forbidden();

    Ok(())
}
