use app::http::handlers::texts;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_redirects_to_texts(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_redirect_to(&route!(texts::index)?);

    Ok(())
}

#[laravel::test]
async fn guests_following_home_end_up_at_login(app: Application) -> laravel::Result<()> {
    app.get("/")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .url("/login");

    Ok(())
}

#[laravel::test]
async fn users_following_home_end_up_at_texts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("texts/Index")
        .url("/texts");

    Ok(())
}
