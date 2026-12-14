use app::http::handlers::ai_settings;
use app::models::{ProviderKey, User};
use laravel::crypt;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_openrouter() -> Application {
    app::testing::configure()
        .with_env("OPENROUTER_API_KEY", "test-key")
        .create()
}

fn app_with_gemini() -> Application {
    app::testing::configure()
        .with_env("GEMINI_API_KEY", "test-key")
        .create()
}

async fn save_key(provider: &str, key: &str) -> laravel::Result<ProviderKey> {
    let key = crypt::encrypt_string(key)?;

    create!(ProviderKey { provider, key }).await
}

#[laravel::test]
async fn non_admins_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    save_key("openrouter", "sk-or-saved").await?;

    app.put("/ai-settings/keys")
        .acting_as(&user)
        .form([("keys[openrouter]", "sk-or-new")])
        .await
        .assert_forbidden();

    app.delete("/ai-settings/keys/openrouter")
        .acting_as(&user)
        .await
        .assert_forbidden();

    assert_eq!(
        ProviderKey::query().sole().await?.decrypted(),
        Some("sk-or-saved".to_owned()),
    );

    Ok(())
}

#[laravel::test]
async fn admins_save_keys_encrypted_and_only_see_the_last_four_characters(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/keys")
        .acting_as(&admin)
        .form([("keys[openrouter]", "  sk-or-secret-1234  "), ("keys[anthropic]", "")])
        .await
        .assert_redirect_to(&route!(ai_settings::edit)?);

    let saved = ProviderKey::query().sole().await?;

    assert_eq!(saved.decrypted(), Some("sk-or-secret-1234".to_owned()));

    let stored = db::query!("SELECT key FROM provider_keys")
        .scalar::<String>()
        .await?
        .unwrap_or_default();

    assert!(!stored.contains("sk-or-secret"), "the key is stored as plain text",);

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_dont_see("sk-or-secret")
        .assert_inertia()
        .equals("providerKeys.0.value", "anthropic")
        .equals("providerKeys.0.source", json!(null))
        .equals("providerKeys.1.value", "openrouter")
        .equals("providerKeys.1.source", "page")
        .equals("providerKeys.1.masked", "••••1234")
        .equals("providers.1.configured", true);

    Ok(())
}

#[laravel::test(app = app_with_gemini)]
async fn the_page_shows_keys_coming_from_env_without_revealing_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("providerKeys.3.value", "gemini")
        .equals("providerKeys.3.source", "env")
        .equals("providerKeys.3.masked", json!(null));

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn a_saved_key_wins_over_the_one_in_env(_app: Application) -> laravel::Result<()> {
    assert_eq!(
        ProviderKey::api_keys().await?.get("openrouter"),
        Some(&"test-key".to_owned()),
    );

    save_key("openrouter", "sk-or-saved").await?;

    assert_eq!(
        ProviderKey::api_keys().await?.get("openrouter"),
        Some(&"sk-or-saved".to_owned()),
    );

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn removing_a_key_falls_back_to_env(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    save_key("openrouter", "sk-or-saved").await?;

    app.delete("/ai-settings/keys/openrouter")
        .acting_as(&admin)
        .await
        .assert_redirect_to(&route!(ai_settings::edit)?);

    app.assert_database_count("provider_keys", 0).await;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("providerKeys.1.source", "env")
        .equals("providers.1.configured", true);

    Ok(())
}

#[laravel::test]
async fn a_provider_with_no_key_anywhere_is_not_configured(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("providerKeys.1.source", json!(null))
        .equals("providers.1.configured", false);

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn a_key_that_cannot_be_decrypted_falls_back_to_env(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    create!(ProviderKey {
        provider: "openrouter",
        key: "not-encrypted",
    })
    .await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("providerKeys.1.source", "page")
        .equals("providerKeys.1.masked", "Unreadable, save it again");

    assert_eq!(
        ProviderKey::api_keys().await?.get("openrouter"),
        Some(&"test-key".to_owned()),
    );

    Ok(())
}

#[laravel::test]
async fn it_rejects_unknown_providers_without_keeping_typed_keys_in_the_session(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/keys")
        .acting_as(&admin)
        .from(&route!(ai_settings::edit)?)
        .form([("keys[openrouter]", "sk-or-typed"), ("keys[acme]", "x")])
        .await
        .assert_invalid(&["keys"])
        .assert_dont_see("sk-or-typed");

    app.assert_database_count("provider_keys", 0).await;

    app.delete("/ai-settings/keys/acme")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}
