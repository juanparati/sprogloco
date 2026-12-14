use app::ai::{AiNotConfigured, FakeCorrector, HelperLanguage, TranslationFailed, instructions, translate};
use app::models::{AiProvider, AiSetting, ExplanationLanguage, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_anthropic() -> Application {
    app::testing::configure()
        .with_env("ANTHROPIC_API_KEY", "test-key")
        .create()
}

fn app_with_anthropic_and_openrouter() -> Application {
    app::testing::configure()
        .with_envs([("ANTHROPIC_API_KEY", "test-key"), ("OPENROUTER_API_KEY", "test-key")])
        .create()
}

fn car_answer() -> serde_json::Value {
    json!({
        "segments": [
            {"text": "Jeg kan lide din ", "type": "unchanged", "original": ""},
            {"text": "røde bil", "type": "translation", "original": "coche rojo"},
        ],
        "mistakes": [],
        "vocabulary": [
            {"phrase": "coche rojo", "danish": "røde bil", "dictionary_form": "rød bil"},
        ],
    })
}

#[laravel::test(app = app_with_anthropic)]
async fn it_returns_the_corrected_text_from_the_ai(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let corrector = FakeCorrector::answering([car_answer()]);

    let translation = translate(&corrector, "Jeg kan lide din {coche rojo}", HelperLanguage::Auto, &user).await?;

    assert_eq!(translation.corrected_text(), "Jeg kan lide din røde bil");
    assert_eq!(translation.vocabulary[0].phrase, "coche rojo");
    assert_eq!(translation.vocabulary[0].danish, "røde bil");
    assert_eq!(translation.vocabulary[0].dictionary_form, "rød bil");
    corrector.assert_corrected("Jeg kan lide din {coche rojo}");

    Ok(())
}

#[laravel::test(app = app_with_anthropic_and_openrouter)]
async fn it_uses_the_saved_provider_and_model(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(AiSetting {
        provider: AiProvider::OpenRouter,
        model: "some/model",
    })
    .await?;
    let corrector = FakeCorrector::answering([car_answer()]);

    translate(&corrector, "Jeg kan lide din {coche rojo}", HelperLanguage::Auto, &user).await?;

    corrector.assert_corrected_where(|correction| {
        correction.provider == AiProvider::OpenRouter && correction.model == "some/model"
    });

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_passes_the_helper_and_explanation_languages_to_the_ai(_app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .state(|user, _| user.explanation_language(ExplanationLanguage::Romanian))
        .create()
        .await?;
    let corrector = FakeCorrector::answering([car_answer()]);

    translate(
        &corrector,
        "Jeg kan lide din {coche rojo}",
        HelperLanguage::Spanish,
        &user,
    )
    .await?;

    corrector.assert_corrected_where(|correction| {
        correction.helper_language == HelperLanguage::Spanish
            && correction.explanation_language == ExplanationLanguage::Romanian
    });

    Ok(())
}

#[laravel::test]
async fn the_instructions_name_the_explanation_and_helper_languages(_app: Application) {
    let spanish = instructions(HelperLanguage::Spanish, ExplanationLanguage::Romanian);

    assert!(spanish.contains("Write each explanation in Romanian"));
    assert!(spanish.contains("most likely in Spanish"));

    let detected = instructions(HelperLanguage::Auto, ExplanationLanguage::English);

    assert!(detected.contains("The braces can be in any language"));
    assert!(detected.contains("Write each explanation in English"));
}

#[laravel::test]
async fn it_fails_without_calling_the_ai_when_no_provider_has_a_key(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let corrector = FakeCorrector::answering([car_answer()]);

    let error = translate(&corrector, "Hej", HelperLanguage::Auto, &user)
        .await
        .expect_err("no provider has a key");

    assert!(error.downcast_ref::<AiNotConfigured>().is_some());
    assert_eq!(error.to_string(), "AI isn't configured yet. Ask your admin.");
    corrector.assert_never_corrected();

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_fails_when_the_provider_errors(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let corrector = FakeCorrector::failing("Provider overloaded");

    let error = translate(&corrector, "Mit hemmelige {secreto}", HelperLanguage::Auto, &user)
        .await
        .expect_err("the provider is down");

    assert!(error.downcast_ref::<TranslationFailed>().is_some());
    assert_eq!(error.to_string(), "Translation failed, try again.");

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_fails_when_the_answer_is_malformed(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let corrector = FakeCorrector::answering([json!({"segments": "not a list"})]);

    let error = translate(&corrector, "Hej", HelperLanguage::Auto, &user)
        .await
        .expect_err("the answer has the wrong shape");

    assert!(error.downcast_ref::<TranslationFailed>().is_some());

    Ok(())
}
