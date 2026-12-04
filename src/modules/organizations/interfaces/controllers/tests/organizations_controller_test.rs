use laravel::testing::prelude::*;

use crate::common::test_support::Tenant;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[laravel::test]
async fn creating_an_organization_makes_you_its_owner(app: Application) -> laravel::Result<()> {
    let user = UserEntity::factory().create().await?;

    app.post("/orgs")
        .acting_as(&user)
        .form([("name", "Acme Inc.")])
        .await
        .assert_redirect_to("/orgs/acme-inc");

    app.get("/orgs")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Organizations/Index")
        .has_count("memberships", 1)
        .equals("memberships.0.slug", "acme-inc")
        .equals("memberships.0.role", "owner");

    Ok(())
}

#[laravel::test]
async fn a_taken_name_gets_a_numbered_slug(app: Application) -> laravel::Result<()> {
    Tenant::create("Acme").await?;
    let user = UserEntity::factory().create().await?;

    app.post("/orgs")
        .acting_as(&user)
        .form([("name", "Acme")])
        .await
        .assert_redirect_to("/orgs/acme-2");

    Ok(())
}

#[laravel::test]
async fn an_outsider_cannot_tell_an_organization_exists(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let outsider = UserEntity::factory().create().await?;

    for path in ["", "/customers", "/orders", "/members"] {
        app.get(acme.path(path)).acting_as(&outsider).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_the_organization(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;

    app.get(acme.path(""))
        .acting_as(&acme.owner)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.customers", 0)
        .has_count("recentOrders", 0);

    Ok(())
}
