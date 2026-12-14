use app::http::handlers::ai_settings;
use app::models::{AiProvider, AiSetting, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_openrouter() -> Application {
    app::testing::configure()
        .with_env("OPENROUTER_API_KEY", "test-key")
        .create()
}

fn app_with_anthropic() -> Application {
    app::testing::configure()
        .with_env("ANTHROPIC_API_KEY", "test-key")
        .create()
}

fn app_with_anthropic_and_gemini() -> Application {
    app::testing::configure()
        .with_envs([("ANTHROPIC_API_KEY", "test-key"), ("GEMINI_API_KEY", "test-key")])
        .create()
}

fn app_with_anthropic_and_openai() -> Application {
    app::testing::configure()
        .with_envs([("ANTHROPIC_API_KEY", "test-key"), ("OPENAI_API_KEY", "test-key")])
        .create()
}

fn app_with_gemini() -> Application {
    app::testing::configure()
        .with_env("GEMINI_API_KEY", "test-key")
        .create()
}

#[laravel::test]
async fn non_admins_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/ai-settings").acting_as(&user).await.assert_forbidden();

    app.put("/ai-settings")
        .acting_as(&user)
        .form([("provider", "anthropic"), ("model", "x")])
        .await
        .assert_forbidden();

    app.assert_database_count("ai_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn the_page_lists_providers_and_marks_those_without_a_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("ai-settings/Edit")
        .has_count("providers", 4)
        .equals("providers.0.value", "anthropic")
        .equals("providers.0.configured", false)
        .equals("providers.1.value", "openrouter")
        .equals("providers.1.configured", true)
        .equals("providers.1.defaultModel", "anthropic/claude-sonnet-5")
        .equals(
            "current",
            json!({
                "provider": "openrouter",
                "model": "anthropic/claude-sonnet-5",
                "saved": false,
            }),
        );

    Ok(())
}

#[laravel::test]
async fn the_page_has_no_current_setting_when_no_provider_has_a_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("current", json!(null));

    Ok(())
}

#[laravel::test(app = app_with_anthropic_and_gemini)]
async fn admins_can_save_the_provider_and_model(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings")
        .acting_as(&admin)
        .form([("provider", "gemini"), ("model", "gemini-custom")])
        .await
        .assert_redirect_to(&route!(ai_settings::edit)?);

    let setting = AiSetting::query().sole().await?;

    assert_eq!(setting.provider, AiProvider::Gemini);
    assert_eq!(setting.model, "gemini-custom");

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn saving_again_updates_the_single_setting(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(AiSetting {
        provider: AiProvider::Anthropic,
        model: "old-model",
    })
    .await?;

    app.put("/ai-settings")
        .acting_as(&admin)
        .form([("provider", "anthropic"), ("model", "new-model")])
        .await
        .assert_redirect();

    assert_eq!(AiSetting::query().sole().await?.model, "new-model");

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_rejects_a_provider_without_an_api_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings")
        .acting_as(&admin)
        .form([("provider", "openai"), ("model", "gpt-model")])
        .await
        .assert_invalid_messages(&[("provider", "Add this provider's API key in the API keys tab first.")]);

    app.assert_database_count("ai_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_rejects_an_empty_model(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings")
        .acting_as(&admin)
        .form([("provider", "anthropic"), ("model", "")])
        .await
        .assert_invalid(&["model"]);

    app.assert_database_count("ai_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic_and_openai)]
async fn the_current_setting_is_the_saved_one_while_its_key_exists(_app: Application) -> laravel::Result<()> {
    create!(AiSetting {
        provider: AiProvider::OpenAi,
        model: "chosen-model",
    })
    .await?;

    let current = AiSetting::current().await?.expect("a provider has a key");

    assert_eq!(current.provider, AiProvider::OpenAi);
    assert_eq!(current.model, "chosen-model");
    assert!(current.saved);

    Ok(())
}

#[laravel::test(app = app_with_gemini)]
async fn the_current_setting_falls_back_to_the_first_provider_with_a_key(_app: Application) -> laravel::Result<()> {
    create!(AiSetting {
        provider: AiProvider::OpenAi,
        model: "chosen-model",
    })
    .await?;

    let current = AiSetting::current().await?.expect("a provider has a key");

    assert_eq!(current.provider, AiProvider::Gemini);
    assert_eq!(current.model, AiProvider::Gemini.default_model());
    assert!(!current.saved);

    Ok(())
}
