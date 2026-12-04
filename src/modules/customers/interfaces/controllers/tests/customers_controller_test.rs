use laravel::testing::prelude::*;

use crate::common::domain::role::Role;
use crate::common::test_support::Tenant;
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;

async fn customer(tenant: &Tenant, name: &str, status: CustomerStatus) -> laravel::Result<Customer> {
    let customers = laravel::resolve::<CustomersService>().await?;
    let details = CustomerDetails {
        name: name.into(),
        ..Default::default()
    };

    Ok(customers.create(&tenant.owner_actor(), details, status).await?)
}

#[laravel::test]
async fn a_member_adds_and_edits_a_customer(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let member = acme.member(Role::Member).await?;

    app.post(acme.path("/customers"))
        .acting_as(&member)
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ADA@example.com"),
            ("company", "Analytical Engines"),
            ("status", "lead"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Customers/Show")
        .equals("customer.email", "ada@example.com")
        .equals("customer.status", "lead")
        .flash("toast", "Added Ada Lovelace.");

    Ok(())
}

#[laravel::test]
async fn the_list_searches_and_filters(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    customer(&acme, "Ada Lovelace", CustomerStatus::Active).await?;
    customer(&acme, "Alan Turing", CustomerStatus::Lead).await?;

    app.get(acme.path("/customers?search=ada"))
        .acting_as(&acme.owner)
        .await
        .assert_inertia()
        .component("Customers/Index")
        .has_count("customers", 1)
        .equals("customers.0.name", "Ada Lovelace");

    app.get(acme.path("/customers?status=lead"))
        .acting_as(&acme.owner)
        .await
        .assert_inertia()
        .has_count("customers", 1)
        .equals("customers.0.name", "Alan Turing");

    Ok(())
}

#[laravel::test]
async fn a_viewer_reads_but_cannot_write(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let viewer = acme.member(Role::Viewer).await?;
    let ada = customer(&acme, "Ada", CustomerStatus::Lead).await?;

    app.get(acme.path(&format!("/customers/{}", ada.id())))
        .acting_as(&viewer)
        .await
        .assert_ok();

    app.post(acme.path("/customers"))
        .acting_as(&viewer)
        .form([("name", "Grace"), ("status", "lead")])
        .await
        .assert_forbidden();

    app.delete(acme.path(&format!("/customers/{}", ada.id())))
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn customers_stay_inside_their_organization(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let globex = Tenant::create("Globex").await?;
    let ada = customer(&acme, "Ada", CustomerStatus::Lead).await?;

    app.get(globex.path(&format!("/customers/{}", ada.id())))
        .acting_as(&globex.owner)
        .await
        .assert_not_found();

    app.get(globex.path("/customers"))
        .acting_as(&globex.owner)
        .await
        .assert_inertia()
        .has_count("customers", 0);

    Ok(())
}
