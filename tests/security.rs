use app::http::handlers::settings::security;
use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_security_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Security")
        .has("passwordRules");

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from(&route!(security::edit)?)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(&route!(security::edit)?);

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_correct(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from(&route!(security::edit)?)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"])
        .assert_redirect_to(&route!(security::edit)?);

    Ok(())
}
