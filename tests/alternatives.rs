use std::sync::Arc;

use app::ai::quota::{self, LIMIT};
use app::ai::{Corrector, FakeCorrector};
use app::models::{ExplanationLanguage, User};
use laravel::testing::prelude::*;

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

fn proposal() -> serde_json::Value {
    json!({
        "alternative": "Jeg synes godt om din røde bil",
        "note": "\"Synes godt om\" is a touch more formal than \"kan lide\".",
    })
}

#[laravel::test]
async fn guests_cannot_ask_for_an_alternative(app: Application) {
    app.post("/alternatives")
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_unauthorized();
}

#[laravel::test(app = app_with_anthropic)]
async fn it_returns_an_alternative_and_stores_nothing(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::proposing([proposal()]));
    let user = User::factory()
        .state(|user, _| user.explanation_language(ExplanationLanguage::Spanish))
        .create()
        .await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_ok()
        .assert_json_path("alternative", "Jeg synes godt om din røde bil")
        .assert_json_path("note", "\"Synes godt om\" is a touch more formal than \"kan lide\".");

    corrector.assert_proposed_for("Jeg kan lide din røde bil");
    app.assert_database_count("texts", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_asks_in_the_users_explanation_language(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::proposing([proposal()]));
    let user = User::factory()
        .state(|user, _| user.explanation_language(ExplanationLanguage::Romanian))
        .create()
        .await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_ok();

    corrector.assert_proposed_where(|request| request.explanation_language == ExplanationLanguage::Romanian);

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_needs_a_text_of_at_most_5000_characters(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::proposing([proposal()]));
    let user = User::factory().create().await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "" }))
        .await
        .assert_invalid(&["text"]);

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "æ".repeat(5001) }))
        .await
        .assert_invalid(&["text"]);

    corrector.assert_never_proposed();

    Ok(())
}

#[laravel::test]
async fn it_refuses_when_no_provider_has_a_key(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::proposing([proposal()]));
    let user = User::factory().create().await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_status(503)
        .assert_json_path("message", "AI isn't configured yet. Ask your admin.");

    corrector.assert_never_proposed();

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_fails_when_the_provider_errors(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::failing("Provider overloaded"));
    let user = User::factory().create().await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_status(502)
        .assert_json_path("message", "Couldn't propose an alternative, try again.");

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn it_fails_when_the_answer_is_malformed(app: Application) -> laravel::Result<()> {
    swap(&app, FakeCorrector::proposing([json!({"alternative": 42})]));
    let user = User::factory().create().await?;

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_status(502);

    Ok(())
}

#[laravel::test(app = app_with_anthropic)]
async fn alternatives_have_their_own_hourly_limit(app: Application) -> laravel::Result<()> {
    let corrector = swap(&app, FakeCorrector::proposing([proposal()]));
    let user = User::factory().create().await?;

    for _ in 0..LIMIT {
        quota::alternatives().consume(&user).await?;
    }

    app.post("/alternatives")
        .acting_as(&user)
        .json(json!({ "text": "Jeg kan lide din røde bil" }))
        .await
        .assert_too_many_requests()
        .assert_json_path(
            "message",
            "You've reached 60 alternatives this hour. Try again in 60 minutes.",
        );

    corrector.assert_never_proposed();

    // Asking for alternatives must not eat the translation budget...
    quota::translations().consume(&user).await?;

    Ok(())
}
