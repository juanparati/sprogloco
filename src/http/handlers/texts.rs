use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::ai::{Corrector, HelperLanguage, PresentedTranslation, translate};
use crate::models::{SpeechSetting, Text, TextPolicy, User};
use crate::support::Toast;

/// Show the user's texts, most recently updated first.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let texts = Text::query()
        .filter(Text::user_id.eq(user.id))
        .order_by(Text::updated_at.desc())
        .order_by(Text::id.desc())
        .paginate(20)
        .await?
        .map(|text| TextSummary {
            id: text.id,
            title: text.display_title(),
            helper_language: text.helper_language.label(),
            updated_at: text.updated_at,
        });

    Ok(inertia::render("texts/Index", props! { texts }))
}

/// Show the editor for a new text.
pub async fn create() -> laravel::Result<Page> {
    editor(None).await
}

/// Show a text in the editor with its latest translation.
pub async fn show(user: Authenticated<User>, text: Text) -> laravel::Result<Page> {
    user.authorize(TextPolicy::view, &text).await?;

    editor(Some(&text)).await
}

#[laravel::input]
#[validate(authenticated)]
pub struct TranslateText {
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(required)]
    pub helper_language: HelperLanguage,
    #[validate(required, max_length(5000))]
    pub body: String,
}

/// Translate a new text and save it together with the result.
pub async fn store(
    corrector: Inject<dyn Corrector>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TranslateText>,
) -> laravel::Result<Created<serde_json::Value>> {
    let translation = translate(&*corrector, &form.body, form.helper_language, &user).await?;

    let mut text = create!(Text {
        user: &user,
        title: form.title,
        helper_language: form.helper_language,
        body: form.body,
        result: translation.clone(),
    })
    .await?;

    text.save_translation(translation).await?;

    Ok(Created(json!({ "url": route!(show, &text)? })))
}

/// Translate an edited text again, replacing the stored result.
pub async fn update(
    corrector: Inject<dyn Corrector>,
    user: Authenticated<User>,
    mut text: Text,
    Valid(form): Valid<TranslateText>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TextPolicy::update, &text).await?;

    let translation = translate(&*corrector, &form.body, form.helper_language, &user).await?;

    update!(text {
        title: form.title,
        helper_language: form.helper_language,
        body: form.body,
    })
    .await?;

    text.save_translation(translation.clone()).await?;

    Ok(Json(json!({ "translation": translation.to_presentation() })))
}

/// Delete a text together with its recorded mistakes and lookups.
pub async fn destroy(user: Authenticated<User>, text: Text) -> laravel::Result<Redirect> {
    user.authorize(TextPolicy::delete, &text).await?;

    let audio = text.audio_path();

    text.delete().await?;

    storage::delete(&audio).await?;

    inertia::flash("toast", Toast::success("Text deleted."))?;

    Ok(redirect!(index))
}

/// A row of the texts list.
#[derive(Serialize)]
struct TextSummary {
    id: u64,
    title: String,
    helper_language: &'static str,
    updated_at: Timestamp,
}

/// The editor, for a new text or an existing one.
async fn editor(text: Option<&Text>) -> laravel::Result<Page> {
    let speech = json!({
        "enabled": SpeechSetting::current().await?.is_some(),
        "fileName": text.map_or_else(|| "sprogloco.mp3".to_owned(), Text::audio_file_name),
    });

    Ok(inertia::render(
        "texts/Edit",
        props! {
            text => text.map(|text| json!({
                "id": text.id,
                "title": text.title,
                "helper_language": text.helper_language,
                "body": text.body,
            })),
            translation => text.map(|text| text.result.to_presentation()),
            helperLanguages => HelperLanguage::options(),
            maxLength => Text::MAX_LENGTH,
            speech,
        },
    ))
}

/// The translation of a text, as the result panel shows it.
pub type Presented = PresentedTranslation;
