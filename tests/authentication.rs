use app::http::handlers::texts;
use app::models::User;
use laravel::testing::prelude::*;

fn app_behind_a_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.0/8")
        .create()
}

#[laravel::test]
async fn the_login_screen_can_be_rendered(app: Application) {
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn users_can_authenticate_using_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(&route!(texts::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_login_screen_does_not_offer_password_reset(app: Application) {
    app.get("/forgot-password").await.assert_not_found();

    app.post("/forgot-password")
        .form([("email", "someone@example.com")])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn users_can_not_authenticate_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await;
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test(app = app_behind_a_proxy)]
async fn redirects_keep_https_behind_a_trusted_proxy(app: Application) {
    app.get("/texts")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("https://localhost/login");
}

#[laravel::test(app = app_behind_a_proxy)]
async fn other_addresses_can_not_claim_https(app: Application) {
    app.get("/texts")
        .with_ip([203, 0, 113, 7])
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("http://localhost/login");
}

#[laravel::test]
async fn the_login_page_is_for_guests_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to(&route!(texts::index)?);

    Ok(())
}
