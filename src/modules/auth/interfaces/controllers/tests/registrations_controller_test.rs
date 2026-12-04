use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_register_and_land_on_their_organizations(app: Application) {
    app.post("/register")
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/orgs")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Ada", "email": "ada@example.com" }))
        .await;
}

#[laravel::test]
async fn registration_needs_a_confirmed_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}
