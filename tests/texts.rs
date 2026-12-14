use std::sync::Arc;

use app::ai::quota::{self, LIMIT};
use app::ai::{Corrector, FakeCorrector, Translation};
use app::http::handlers::texts;
use app::models::{Text, TextLookup, TextMistake, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn app_with_anthropic() -> Application {
    app::testing::configure()
        .with_env("ANTHROPIC_API_KEY", "test-key")
        .create()
}

fn swap(app: &Application, corrector: FakeCorrector) -> Arc<FakeCorrector> {
    let corrector = Arc::new(corrector);

    app.swap_as(Arc::clone(&corrector) as Arc<dyn Corrector>);

    corrector
}

fn payload() -> serde_json::Value {
    json!({
        "title": "",
        "helper_language": "auto",
        "body": "Jeg kan lide din {coche rojo}",
    })
}

fn payload_with(overrides: serde_json::Value) -> serde_json::Value {
    let mut payload = payload();

    for (field, value) in overrides.as_object().expect("an object of overrides") {
        payload[field] = value.clone();
    }

    payload
}

fn visit_answer() -> serde_json::Value {
    json!({
        "segments": [
            {"text": "I går ", "type": "unchanged", "original": ""},
            {"text": "besøgte jeg", "type": "correction", "original": "jeg {visite}"},
            {"text": " Aarhus", "type": "unchanged", "original": ""},
        ],
        "mistakes": [{
            "original": "I går jeg",
            "correction": "I går besøgte jeg",
            "category": "word_order",
            "explanation": "In a Danish main clause the verb comes second.",
        }],
        "vocabulary": [{"phrase": "visite", "danish": "besøgte", "dictionary_form": "besøge"}],
    })
}

fn fixed_visit_answer() -> serde_json::Value {
    json!({
        "segments": [{"text": "I går besøgte jeg Aarhus", "type": "unchanged", "original": ""}],
        "mistakes": [],
        "vocabulary": [],
    })
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/texts").await.assert_redirect_to("/login");

    app.post("/texts")
        .json(json!({"helper_language": "auto", "body": "Hej"}))
        .await
        .assert_unauthorized();

    app.post("/private-translations")
        .json(json!({"helper_language": "auto", "body": "Hej"}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn the_list_shows_only_the_users_texts_most_recently_updated_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Text::factory() {
        user: &user,
        title: Some("Older"),
        updated_at: laravel::now().minus(1.days()),
    })
    .await?;
    create!(Text::factory() { user: &user, title: Some("Newer") }).await?;
    create!(Text::factory() { title: Some("Someone else") }).await?;

    app.get("/texts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("texts/Index")
        .has_count("texts.data", 2)
        .equals("texts.data.0.title", "Newer")
        .equals("texts.data.1.title", "Older");

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_start_of_the_corrected_text_when_there_is_no_title(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Text::factory() { user: &user }).await?;

    app.get("/texts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("texts.data.0.title", "Jeg kan lide din røde bil")
        .equals("texts.data.0.helper_language", "Auto");

    Ok(())
}

#[laravel::test]
async fn the_list_shows_20_texts_per_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Text::factory().count(21).for_(Text::user, &user).create().await?;

    app.get("/texts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("texts.data", 20)
        .equals("texts.last_page", 2);

    Ok(())
}

#[laravel::test]
async fn the_editor_shows_a_text_with_its_translation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user, title: Some("Bilen") }).await?;

    app.get(&route!(texts::show, &text)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("texts/Edit")
        .equals("text.title", "Bilen")
        .equals("text.body", "Jeg kan lide din {coche rojo}")
        .equals("translation.text", "Jeg kan lide din røde bil")
        .equals("maxLength", 5000);

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn texts_of_other_users_are_not_found_even_for_admins(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::answering([visit_answer()]));
    let admin = User::factory().admin().create().await?;
    let text = create!(Text::factory() {}).await?;

    app.get(&route!(texts::show, &text)?)
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.put(&route!(texts::update, &text)?)
        .acting_as(&admin)
        .json(json!({"helper_language": "auto", "body": "Hej"}))
        .await
        .assert_not_found();

    app.delete(&route!(texts::destroy, &text)?)
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.assert_model_exists(&text).await;
    corrector.assert_never_corrected();

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn translating_a_new_text_saves_it_with_its_mistakes_and_lookups(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    let response = app
        .post("/texts")
        .acting_as(&user)
        .json(json!({
            "title": "Aarhus",
            "helper_language": "es",
            "body": "I går jeg {visite} Aarhus",
        }))
        .await;

    response.assert_created();

    let text = Text::query().sole().await?;

    response.assert_exact_json(json!({ "url": route!(texts::show, &text)? }));

    assert_eq!(text.user_id, user.id);
    assert_eq!(text.title.as_deref(), Some("Aarhus"));
    assert_eq!(text.helper_language, app::ai::HelperLanguage::Spanish);
    assert_eq!(text.body, "I går jeg {visite} Aarhus");
    assert_eq!(text.result.corrected_text(), "I går besøgte jeg Aarhus");

    let mistake = TextMistake::query().sole().await?;

    assert_eq!(mistake.category, app::ai::MistakeCategory::WordOrder);
    assert_eq!(mistake.original, "I går jeg");
    assert_eq!(TextLookup::query().sole().await?.dictionary_form, "besøge");

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn translating_validates_the_text(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    app.post("/texts")
        .acting_as(&user)
        .json(json!({
            "title": "a".repeat(256),
            "helper_language": "fr",
            "body": "",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title", "helper_language", "body"]);

    app.assert_database_count("texts", 0).await;
    corrector.assert_never_corrected();

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn translating_rejects_texts_over_5000_characters(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    app.post("/texts")
        .acting_as(&user)
        .json(json!({
            "helper_language": "auto",
            "body": "æ".repeat(5001),
        }))
        .await
        .assert_invalid(&["body"]);

    corrector.assert_never_corrected();

    Ok(())
}

#[laravel::test]
async fn translating_without_a_configured_provider_saves_nothing(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    app.post("/texts")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_status(503)
        .assert_json_path("message", "AI isn't configured yet. Ask your admin.");

    app.assert_database_count("texts", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn a_failed_translation_saves_nothing(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::failing("Provider overloaded"));
    let user = User::factory().create().await?;

    app.post("/texts")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_status(502)
        .assert_json_path("message", "Translation failed, try again.");

    app.assert_database_count("texts", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn translating_is_refused_once_the_hourly_quota_is_used_up(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    for _ in 0..LIMIT {
        quota::translations().consume(&user).await?;
    }

    app.post("/texts")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_too_many_requests()
        .assert_json_path(
            "message",
            "You've reached 60 translations this hour. Try again in 60 minutes.",
        );

    app.assert_database_count("texts", 0).await;
    corrector.assert_never_corrected();

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn translating_again_replaces_the_result_and_keeps_earlier_mistakes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut text = create!(Text::factory() {
        user: &user,
        body: "I går jeg {visite} Aarhus",
    })
    .await?;
    text.save_translation(Translation::from_answer(visit_answer())?).await?;

    swap(&app, FakeCorrector::answering([fixed_visit_answer()]));

    let response = app
        .put(&route!(texts::update, &text)?)
        .acting_as(&user)
        .json(json!({
            "title": "Fixed",
            "helper_language": "auto",
            "body": "I går besøgte jeg Aarhus",
        }))
        .await;

    response
        .assert_ok()
        .assert_json_path("translation.text", "I går besøgte jeg Aarhus")
        .assert_json_path("translation.mistakes", json!([]));

    let text = Text::find_or_fail(text.id).await?;

    assert_eq!(text.title.as_deref(), Some("Fixed"));
    assert_eq!(text.body, "I går besøgte jeg Aarhus");
    assert!(text.result.mistakes.is_empty());
    app.assert_database_count("text_mistakes", 1).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn the_same_mistake_counts_once_per_text(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() {
        user: &user,
        body: "I går jeg {visite} Aarhus",
    })
    .await?;
    swap(&app, FakeCorrector::answering([visit_answer(), visit_answer()]));

    for body in ["I går jeg {visite} Aarhus", "I går jeg {visite} Aarhus!"] {
        app.put(&route!(texts::update, &text)?)
            .acting_as(&user)
            .json(json!({"helper_language": "auto", "body": body}))
            .await
            .assert_ok();
    }

    app.assert_database_count("text_mistakes", 1).await;
    app.assert_database_count("text_lookups", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_text_removes_its_mistakes_and_lookups(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;
    create!(TextMistake::factory() { text: &text }).await?;
    create!(TextLookup::factory() { text: &text }).await?;

    app.delete(&route!(texts::destroy, &text)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(&route!(texts::index)?);

    app.assert_model_missing(&text).await;
    app.assert_database_count("text_mistakes", 0).await;
    app.assert_database_count("text_lookups", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn private_translations_return_the_result_and_store_nothing(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::answering([visit_answer()]));
    let user = User::factory().create().await?;

    app.post("/private-translations")
        .acting_as(&user)
        .json(json!({
            "title": "Secret",
            "helper_language": "auto",
            "body": "I går jeg {visite} Aarhus",
        }))
        .await
        .assert_ok()
        .assert_json_path("translation.text", "I går besøgte jeg Aarhus")
        .assert_json_path("translation.mistakes.0.category_label", "Word order");

    app.assert_database_count("texts", 0).await;
    app.assert_database_count("text_mistakes", 0).await;
    app.assert_database_count("text_lookups", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn failed_and_private_translations_count_toward_the_quota_but_invalid_ones_do_not(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..LIMIT - 2 {
        quota::translations().consume(&user).await?;
    }

    swap(&app, FakeCorrector::failing("Provider overloaded"));

    app.post("/texts")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_status(502);

    swap(&app, FakeCorrector::answering([visit_answer()]));

    app.post("/private-translations")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_ok();

    app.post("/texts")
        .acting_as(&user)
        .json(payload_with(json!({"body": ""})))
        .await
        .assert_unprocessable();

    app.post("/texts")
        .acting_as(&user)
        .json(payload())
        .await
        .assert_too_many_requests();

    Ok(())
}
