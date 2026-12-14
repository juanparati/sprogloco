use app::http::handlers::users;
use app::models::{ExplanationLanguage, User};
use laravel::hash;
use laravel::testing::prelude::*;

fn valid_payload() -> Vec<(String, String)> {
    [
        ("name", "María"),
        ("email", "maria@example.com"),
        ("password", "a-secret-password"),
        ("is_admin", "0"),
        ("explanation_language", "en"),
    ]
    .map(|(field, value)| (field.to_owned(), value.to_owned()))
    .to_vec()
}

fn payload_with(overrides: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut payload = valid_payload();

    for (field, value) in overrides {
        payload.retain(|(name, _)| name != field);
        payload.push(((*field).to_owned(), (*value).to_owned()));
    }

    payload
}

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/users").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn non_admins_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get("/users").acting_as(&user).await.assert_forbidden();

    app.post("/users")
        .acting_as(&user)
        .form(valid_payload())
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &other)?)
        .acting_as(&user)
        .form(valid_payload())
        .await
        .assert_forbidden();

    app.delete(&route!(users::destroy, &other)?)
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_database_count("users", 2).await;

    Ok(())
}

#[laravel::test]
async fn admins_see_every_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory()
        .admin()
        .state(|user, _| user.name("Ada"))
        .create()
        .await?;
    User::factory().state(|user, _| user.name("Bo")).create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("users/Index")
        .has_count("users", 2)
        .equals("users.0.name", "Ada")
        .equals("users.0.is_admin", true)
        .equals("users.1.name", "Bo")
        .missing("users.0.password")
        .has_count("explanationLanguages", 4);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form(payload_with(&[
            ("email", "Maria@Example.com"),
            ("explanation_language", "es"),
        ]))
        .await
        .assert_redirect_to(&route!(users::index)?);

    let user = User::query()
        .filter(User::email.eq("maria@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "María");
    assert!(!user.is_admin);
    assert_eq!(user.explanation_language, ExplanationLanguage::Spanish);
    assert!(hash::check("a-secret-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_other_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form(payload_with(&[("is_admin", "1")]))
        .await
        .assert_redirect();

    let user = User::query()
        .filter(User::email.eq("maria@example.com"))
        .first_or_fail()
        .await?;

    assert!(user.is_admin);

    Ok(())
}

#[laravel::test]
async fn creating_a_user_requires_name_email_password_and_language(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form(Vec::<(&str, &str)>::new())
        .await
        .assert_invalid(&["name", "email", "password", "explanation_language"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn creating_a_user_rejects_an_email_that_is_taken_regardless_of_case(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory()
        .state(|user, _| user.email("maria@example.com"))
        .create()
        .await?;

    app.post("/users")
        .acting_as(&admin)
        .form(payload_with(&[("email", "MARIA@example.com")]))
        .await
        .assert_invalid_messages(&[("email", "already been taken")]);

    app.assert_database_count("users", 2).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_update_users_and_keep_the_password_when_left_blank(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.put(&route!(users::update, &user)?)
        .acting_as(&admin)
        .form(payload_with(&[
            ("name", "Renamed"),
            ("email", "renamed@example.com"),
            ("password", ""),
            ("is_admin", "1"),
            ("explanation_language", "ro"),
        ]))
        .await
        .assert_redirect_to(&route!(users::index)?);

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Renamed");
    assert_eq!(user.email, "renamed@example.com");
    assert!(user.is_admin);
    assert_eq!(user.explanation_language, ExplanationLanguage::Romanian);
    assert!(hash::check("password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn admins_can_set_a_new_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.put(&route!(users::update, &user)?)
        .acting_as(&admin)
        .form(payload_with(&[
            ("email", user.email.as_str()),
            ("password", "a-brand-new-password"),
        ]))
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("a-brand-new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_remove_their_own_admin_rights(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put(&route!(users::update, &admin)?)
        .acting_as(&admin)
        .form(payload_with(&[("email", admin.email.as_str()), ("is_admin", "0")]))
        .await
        .assert_invalid_messages(&[("is_admin", "You can't remove your own admin rights.")]);

    assert!(User::find_or_fail(admin.id).await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_other_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.delete(&route!(users::destroy, &user)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(&route!(users::index)?);

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn admins_cannot_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete(&route!(users::destroy, &admin)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin).await;

    Ok(())
}
