use app::ai::{Translation, quota};
use app::http::handlers::{text_speech, texts, users};
use app::models::{SpeechProvider, SpeechSetting, Text, User};
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

fn app_with_openrouter() -> Application {
    app::testing::configure()
        .with_env("OPENROUTER_API_KEY", "test-key")
        .create()
}

async fn turn_speech_on() -> laravel::Result<SpeechSetting> {
    create!(SpeechSetting {
        provider: SpeechProvider::OpenRouter,
        model: "elevenlabs/eleven-multilingual-v2",
        voice: "matilda",
    })
    .await
}

fn fake_audio(bytes: &'static str) -> client::HttpFake {
    client::fake().with("*", client::response().header("content-type", "audio/mpeg").body(bytes))
}

#[laravel::test(app = app_with_openrouter)]
async fn the_editor_offers_the_player_only_when_text_to_speech_is_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user, title: Some("Min røde bil") }).await?;

    app.get(&route!(texts::show, &text)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("speech.enabled", false);

    turn_speech_on().await?;

    app.get(&route!(texts::show, &text)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("speech.enabled", true)
        .equals("speech.fileName", "sprogloco-min-rode-bil.mp3");

    app.get("/texts/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("speech.fileName", "sprogloco.mp3");

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn the_first_play_generates_and_stores_the_audio_of_the_plain_corrected_text(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = fake_audio("mp3-bytes");
    turn_speech_on().await?;

    let user = User::factory().create().await?;
    let mut text = create!(Text::factory() { user: &user }).await?;
    text.save_translation(Translation::from_answer(json!({
        "segments": [{"text": "**Hej** Bo", "type": "unchanged", "original": ""}],
        "mistakes": [],
        "vocabulary": [],
    }))?)
    .await?;

    let response = app.post(&route!(text_speech::store, &text)?).acting_as(&user).await;

    response.assert_ok().assert_header("content-type", "audio/mpeg");

    assert_eq!(response.text(), "mp3-bytes");
    disk.assert_exists(&text.audio_path()).await;

    http.assert_sent(|request| {
        request.url().contains("openrouter.ai")
            && request.data()["input"] == "Hej Bo"
            && request.data()["voice"] == "matilda"
            && request.data()["model"] == "elevenlabs/eleven-multilingual-v2"
    });

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn playing_again_uses_the_stored_audio_without_counting_toward_the_limit(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = fake_audio("mp3-bytes");
    turn_speech_on().await?;

    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    app.post(&route!(text_speech::store, &text)?)
        .acting_as(&user)
        .await
        .assert_ok();

    for _ in 0..quota::LIMIT - 1 {
        quota::speech().consume(&user).await?;
    }

    let response = app.post(&route!(text_speech::store, &text)?).acting_as(&user).await;

    response.assert_ok();
    assert_eq!(response.text(), "mp3-bytes");
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn translating_again_deletes_the_stored_audio(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mut text = create!(Text::factory() {}).await?;

    storage::put(&text.audio_path(), "old-audio").await?;

    let translation = text.result.clone();
    text.save_translation(translation).await?;

    disk.assert_missing(&text.audio_path()).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_text_deletes_its_audio(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    storage::put(&text.audio_path(), "audio").await?;

    app.delete(&route!(texts::destroy, &text)?)
        .acting_as(&user)
        .await
        .assert_redirect();

    disk.assert_missing(&text.audio_path()).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_their_audio(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    storage::put(&text.audio_path(), "audio").await?;

    app.delete(&route!(users::destroy, &user)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    disk.assert_missing(&text.audio_path()).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn audio_of_other_users_texts_is_not_found(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = fake_audio("mp3-bytes");
    turn_speech_on().await?;

    let text = create!(Text::factory() {}).await?;
    let admin = User::factory().admin().create().await?;

    app.post(&route!(text_speech::store, &text)?)
        .acting_as(&admin)
        .await
        .assert_not_found();

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn private_texts_are_read_without_storing_anything(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = fake_audio("private-mp3");
    turn_speech_on().await?;

    let user = User::factory().create().await?;

    let response = app
        .post("/speech")
        .acting_as(&user)
        .json(json!({ "text": "# Hemmelig\n\nJeg kan lide din **røde** bil." }))
        .await;

    response.assert_ok().assert_header("content-type", "audio/mpeg");

    assert_eq!(response.text(), "private-mp3");

    http.assert_sent(|request| request.data()["input"] == "Hemmelig\nJeg kan lide din røde bil.");

    disk.assert_missing("speech").await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn the_private_text_must_be_present_and_at_most_10000_characters(app: Application) -> laravel::Result<()> {
    let http = fake_audio("mp3-bytes");
    turn_speech_on().await?;

    let user = User::factory().create().await?;

    app.post("/speech")
        .acting_as(&user)
        .json(json!({ "text": "" }))
        .await
        .assert_invalid(&["text"]);

    app.post("/speech")
        .acting_as(&user)
        .json(json!({ "text": "æ".repeat(10001) }))
        .await
        .assert_invalid(&["text"]);

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn it_refuses_when_text_to_speech_is_off(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = fake_audio("mp3-bytes");

    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    app.post(&route!(text_speech::store, &text)?)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(503)
        .assert_json_path("message", "Text-to-speech isn't configured. Ask your admin.");

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn speech_has_its_own_hourly_limit_separate_from_translations(app: Application) -> laravel::Result<()> {
    let http = fake_audio("mp3-bytes");
    turn_speech_on().await?;

    let user = User::factory().create().await?;

    for _ in 0..quota::LIMIT {
        quota::speech().consume(&user).await?;
    }

    app.post("/speech")
        .acting_as(&user)
        .json(json!({ "text": "Hej" }))
        .await
        .assert_too_many_requests()
        .assert_json_path(
            "message",
            "You've reached 60 audio generations this hour. Try again in 60 minutes.",
        );

    http.assert_nothing_sent();
    quota::translations().consume(&user).await?;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn a_failed_request_stores_nothing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = client::fake().with("*", 503);
    turn_speech_on().await?;

    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    app.post(&route!(text_speech::store, &text)?)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(502)
        .assert_json_path("message", "Couldn't create the audio, try again.");

    disk.assert_missing(&text.audio_path()).await;

    Ok(())
}

#[laravel::test(app = app_with_openrouter)]
async fn audio_a_browser_cant_play_is_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with(
        "*",
        client::response().header("content-type", "audio/pcm").body("raw-pcm"),
    );
    turn_speech_on().await?;

    let user = User::factory().create().await?;

    app.post("/speech")
        .acting_as(&user)
        .json(json!({ "text": "Hej" }))
        .await
        .assert_status(502);

    Ok(())
}
