use app::http::handlers::settings::profile;
use app::models::{ExplanationLanguage, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn profile_information_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", "test@example.com"),
            ("explanation_language", "es"),
        ])
        .await
        .assert_redirect_to(&route!(profile::edit)?);

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert_eq!(user.explanation_language, ExplanationLanguage::Spanish);
    assert!(user.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_explanation_language_must_be_supported(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", user.name.as_str()),
            ("email", user.email.as_str()),
            ("explanation_language", "fr"),
        ])
        .await
        .assert_invalid(&["explanation_language"]);

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.explanation_language, ExplanationLanguage::English);

    Ok(())
}

#[laravel::test]
async fn the_email_is_stored_in_lowercase_so_the_user_can_still_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", "Test@Example.com"),
            ("explanation_language", "en"),
        ])
        .await
        .assert_valid(&["email"]);

    assert_eq!(User::find_or_fail(user.id).await?.email, "test@example.com");

    app.post("/login")
        .form([("email", "Test@Example.com"), ("password", "password")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&User::find_or_fail(user.id).await?);

    Ok(())
}

#[laravel::test]
async fn the_email_must_be_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("taken@example.com"))
        .create()
        .await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", "Taken@Example.com"),
            ("explanation_language", "en"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_email_verification_status_survives_an_unchanged_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", user.email.as_str()),
            ("explanation_language", "en"),
        ])
        .await
        .assert_redirect_to(&route!(profile::edit)?);

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_their_own_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_method_not_allowed();

    app.assert_model_exists(&user).await;

    Ok(())
}
