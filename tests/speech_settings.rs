use app::http::handlers::ai_settings;
use app::models::{SpeechProvider, SpeechSetting, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_openrouter() -> Application {
    app::testing::configure()
        .with_env("OPENROUTER_API_KEY", "test-key")
        .create()
}

fn app_with_eleven() -> Application {
    app::testing::configure()
        .with_env("ELEVENLABS_API_KEY", "test-key")
        .create()
}

fn payload() -> serde_json::Value {
    json!({
        "provider": "openrouter",
        "model": "elevenlabs/eleven-multilingual-v2",
        "voice": "matilda",
    })
}

fn payload_with(overrides: serde_json::Value) -> serde_json::Value {
    let mut payload = payload();

    for (field, value) in overrides.as_object().expect("an object of overrides") {
        payload[field] = value.clone();
    }

    payload
}

fn fake_audio(bytes: &'static str) -> client::HttpFake {
    client::fake().with("*", client::response().header("content-type", "audio/mpeg").body(bytes))
}

#[laravel::test(app = app_with_openrouter)]
async fn non_admins_are_forbidden(app: Application) -> laravel::Result<()> {
    let http = fake_audio("mp3-bytes");
    let user = User::factory().create().await?;

    app.put("/ai-settings/speech")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_forbidden();

    app.post("/ai-settings/speech/sample")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_forbidden();

    app.assert_database_count("speech_settings", 0).await;
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = app_with_eleven)]
async fn the_settings_page_lists_speech_providers_and_their_defaults(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/ai-settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("speechProviders", 2)
        .equals("speechProviders.0.value", "openrouter")
        .equals("speechProviders.0.configured", false)
        .equals("speechProviders.0.defaultModel", "mistralai/voxtral-mini-tts-3-0")
        .equals("speechProviders.0.defaultVoice", "gb_jane_neutral")
        .equals("speechProviders.1.value", "eleven")
        .equals("speechProviders.1.configured", true)
        .equals("speechProviders.1.defaultModel", "eleven_multilingual_v2")
        .equals("speechProviders.1.defaultVoice", "XrExE9yKIg1WjnnlVkGX")
        .equals("speech", json!(null));

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn admins_can_turn_text_to_speech_on(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(payload())
        .await
        .assert_redirect_to(&route!(ai_settings::edit)?);

    let setting = SpeechSetting::query().sole().await?;

    assert_eq!(setting.provider, SpeechProvider::OpenRouter);
    assert_eq!(setting.model, "elevenlabs/eleven-multilingual-v2");
    assert_eq!(setting.voice, "matilda");

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn admins_can_turn_text_to_speech_off(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    create!(SpeechSetting {
        provider: SpeechProvider::OpenRouter,
        model: "elevenlabs/eleven-multilingual-v2",
        voice: "matilda",
    })
    .await?;

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(json!({ "provider": null }))
        .await
        .assert_redirect();

    app.assert_database_count("speech_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn it_rejects_a_provider_without_an_api_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(payload_with(json!({ "provider": "eleven" })))
        .await
        .assert_invalid_messages(&[("provider", "Add this provider's API key in the API keys tab first.")]);

    app.assert_database_count("speech_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn it_rejects_gemini_speech_models_on_openrouter(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(payload_with(json!({ "model": "google/gemini-3.8-flash-lite-tts" })))
        .await
        .assert_invalid_messages(&[(
            "model",
            "Browsers can't play the audio from Gemini speech models. Choose another model.",
        )]);

    app.assert_database_count("speech_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn it_requires_a_model_and_voice_when_a_provider_is_chosen(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(json!({ "provider": "openrouter", "model": "", "voice": "" }))
        .await
        .assert_invalid(&["model"]);

    app.put("/ai-settings/speech")
        .acting_as(&admin)
        .json(json!({ "provider": "openrouter", "model": "a-model", "voice": "" }))
        .await
        .assert_invalid(&["voice"]);

    app.assert_database_count("speech_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_eleven)]
async fn try_it_reads_a_danish_sentence_with_the_unsaved_form_values(app: Application) -> laravel::Result<()> {
    let http = fake_audio("sample-mp3");
    let admin = User::factory().admin().create().await?;

    let response = app
        .post("/ai-settings/speech/sample")
        .acting_as(&admin)
        .json(json!({
            "provider": "eleven",
            "model": "eleven_multilingual_v2",
            "voice": "some-voice-id",
        }))
        .await;

    response.assert_ok().assert_header("content-type", "audio/mpeg");

    assert_eq!(response.text(), "sample-mp3");

    http.assert_sent(|request| {
        request.url() == "https://api.elevenlabs.io/v1/text-to-speech/some-voice-id"
            && request.has_header("xi-api-key", "test-key")
            && request.data()["model_id"] == "eleven_multilingual_v2"
            && request.data()["text"]
                .as_str()
                .is_some_and(|text| text.contains("Hej!"))
    });

    app.assert_database_count("speech_settings", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn try_it_needs_a_provider(app: Application) -> laravel::Result<()> {
    let http = fake_audio("mp3-bytes");
    let admin = User::factory().admin().create().await?;

    app.post("/ai-settings/speech/sample")
        .acting_as(&admin)
        .json(payload_with(json!({ "provider": null })))
        .await
        .assert_invalid(&["provider"]);

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn text_to_speech_is_off_when_the_saved_providers_key_is_removed(_app: Application) -> laravel::Result<()> {
    create!(SpeechSetting {
        provider: SpeechProvider::OpenRouter,
        model: "elevenlabs/eleven-multilingual-v2",
        voice: "matilda",
    })
    .await?;

    assert!(SpeechSetting::current().await?.is_none());

    Ok(())
}
