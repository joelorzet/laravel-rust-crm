use laravel::testing::prelude::*;

use crate::common::domain::role::Role;
use crate::common::test_support::Tenant;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[laravel::test]
async fn an_owner_adds_people_by_email(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let ada = UserEntity::factory().create().await?;

    app.post(acme.path("/members"))
        .acting_as(&acme.owner)
        .form([("email", ada.email.to_uppercase().as_str()), ("role", "member")])
        .await
        .assert_redirect_to(acme.path("/members"));

    app.get(acme.path("/members"))
        .acting_as(&ada)
        .await
        .assert_inertia()
        .component("Members/Index")
        .has_count("members", 2)
        .equals("members.1.email", ada.email.as_str())
        .equals("members.1.role", "member")
        .equals("members.1.isYou", true);

    Ok(())
}

#[laravel::test]
async fn only_registered_people_can_be_added_once(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let ada = acme.member(Role::Member).await?;
    let members = acme.path("/members");

    for email in ["nobody@example.com", ada.email.as_str()] {
        app.post(&members)
            .acting_as(&acme.owner)
            .from(&members)
            .form([("email", email), ("role", "member")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    Ok(())
}

#[laravel::test]
async fn admins_manage_members_but_not_other_admins(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let admin = acme.member(Role::Admin).await?;
    let member = acme.member(Role::Member).await?;
    let newcomer = UserEntity::factory().create().await?;

    app.put(acme.path(&format!("/members/{}", member.id)))
        .acting_as(&admin)
        .form([("role", "viewer")])
        .await
        .assert_redirect();

    app.post(acme.path("/members"))
        .acting_as(&admin)
        .form([("email", newcomer.email.as_str()), ("role", "admin")])
        .await
        .assert_forbidden();

    app.delete(acme.path(&format!("/members/{}", acme.owner.id)))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_database_has(
        "organization_members",
        json!({ "user_id": member.id, "role": "viewer" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn members_and_viewers_cannot_manage_anyone(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let newcomer = UserEntity::factory().create().await?;

    for role in [Role::Member, Role::Viewer] {
        let user = acme.member(role).await?;

        app.post(acme.path("/members"))
            .acting_as(&user)
            .form([("email", newcomer.email.as_str()), ("role", "viewer")])
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn an_organization_always_keeps_an_owner(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let co_owner = acme.member(Role::Owner).await?;
    let members = acme.path("/members");

    app.put(acme.path(&format!("/members/{}", acme.owner.id)))
        .acting_as(&co_owner)
        .form([("role", "admin")])
        .await
        .assert_redirect();

    app.put(acme.path(&format!("/members/{}", co_owner.id)))
        .acting_as(&acme.owner)
        .from(&members)
        .form([("role", "member")])
        .await
        .assert_forbidden();

    app.delete(acme.path(&format!("/members/{}", acme.owner.id)))
        .acting_as(&co_owner)
        .from(&members)
        .await
        .assert_redirect();

    app.assert_database_missing("organization_members", json!({ "user_id": acme.owner.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn nobody_changes_their_own_membership(app: Application) -> laravel::Result<()> {
    let acme = Tenant::create("Acme").await?;
    let members = acme.path("/members");

    app.put(acme.path(&format!("/members/{}", acme.owner.id)))
        .acting_as(&acme.owner)
        .from(&members)
        .form([("role", "viewer")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    app.assert_database_has(
        "organization_members",
        json!({ "user_id": acme.owner.id, "role": "owner" }),
    )
    .await;

    Ok(())
}
