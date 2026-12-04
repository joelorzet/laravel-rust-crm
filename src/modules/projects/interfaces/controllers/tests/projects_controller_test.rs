use laravel::testing::prelude::*;

use crate::common::domain::role::Role;
use crate::common::test_support::Tenant;

#[laravel::test]
async fn a_member_runs_a_project_through_its_lifecycle(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let member = acme.member(Role::Member).await?;

    app.post(acme.path("/projects"))
        .acting_as(&member)
        .form([("name", "  Apollo "), ("description", "To the moon")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Projects/Show")
        .equals("project.name", "Apollo")
        .equals("project.nextStatuses", json!(["active"]));

    let id: String = laravel::db::table("projects").value("id").await?.unwrap_or_default();

    app.put(acme.path(&format!("/projects/{id}/status")))
        .acting_as(&member)
        .form([("status", "active")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("project.status", "active");

    Ok(())
}

#[laravel::test]
async fn every_member_sees_the_organizations_projects(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let viewer = acme.member(Role::Viewer).await?;

    app.post(acme.path("/projects"))
        .acting_as(&acme.owner)
        .form([("name", "Apollo")])
        .await
        .assert_redirect();

    app.get(acme.path("/projects"))
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1);

    app.post(acme.path("/projects"))
        .acting_as(&viewer)
        .form([("name", "Gemini")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_name_is_unique_until_the_project_is_deleted(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;

    app.post(acme.path("/projects"))
        .acting_as(&acme.owner)
        .form([("name", "Apollo")])
        .await
        .assert_redirect();

    app.post(acme.path("/projects"))
        .acting_as(&acme.owner)
        .from(&acme.path("/projects"))
        .form([("name", "Apollo")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    let id: String = laravel::db::table("projects").value("id").await?.unwrap_or_default();

    app.delete(acme.path(&format!("/projects/{id}")))
        .acting_as(&acme.owner)
        .await
        .assert_redirect_to(acme.path("/projects"));

    app.post(acme.path("/projects"))
        .acting_as(&acme.owner)
        .form([("name", "Apollo")])
        .await
        .assert_redirect();

    Ok(())
}
