use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::ai::{SpeechChoice, speak};
use crate::http::handlers::ai_settings;
use crate::http::handlers::speech::mp3;
use crate::models::{ProviderKey, SpeechProvider, SpeechSetting, User};
use crate::support::Toast;

/// The sentence the "Try it" button reads aloud.
const SAMPLE: &str = "Hej! Sådan lyder jeg, når jeg læser dine tekster højt.";

#[laravel::input]
#[validate(authenticated)]
pub struct EditedSpeechSettings {
    pub provider: Option<SpeechProvider>,
    #[validate(max_length(255))]
    pub model: Option<String>,
    #[validate(max_length(255))]
    pub voice: Option<String>,
}

/// Save the text-to-speech provider, model and voice, or turn text-to-speech off.
pub async fn update(Valid(form): Valid<EditedSpeechSettings>) -> laravel::Result<Redirect> {
    let Some(provider) = form.provider else {
        SpeechSetting::query().delete().await?;

        inertia::flash("toast", Toast::success("Text-to-speech settings saved."))?;

        return Ok(redirect!(ai_settings::edit));
    };

    let (model, voice) = validated(provider, form.model, form.voice).await?;

    match SpeechSetting::query().first().await? {
        Some(mut setting) => {
            update!(setting { provider, model, voice }).await?;
        }
        None => {
            create!(SpeechSetting { provider, model, voice }).await?;
        }
    }

    inertia::flash("toast", Toast::success("Text-to-speech settings saved."))?;

    Ok(redirect!(ai_settings::edit))
}

/// Read a short Danish sentence with the provider, model and voice in the form, saved or not.
pub async fn sample(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<EditedSpeechSettings>,
) -> laravel::Result<Response> {
    let Some(provider) = form.provider else {
        invalid!(provider => "The provider field is required.");
    };

    let (model, voice) = validated(provider, form.model, form.voice).await?;

    let audio = speak(SAMPLE, &user, Some(SpeechChoice { provider, model, voice })).await?;

    Ok(mp3(audio))
}

/// Check the provider has a key and that browsers can play what the model returns.
async fn validated(
    provider: SpeechProvider,
    model: Option<String>,
    voice: Option<String>,
) -> laravel::Result<(String, String)> {
    if !ProviderKey::api_keys().await?.contains_key(provider.value()) {
        invalid!(provider => "Add this provider's API key in the API keys tab first.");
    }

    let Some(model) = model.filter(|model| !model.trim().is_empty()) else {
        invalid!(model => "The model field is required.");
    };

    let Some(voice) = voice.filter(|voice| !voice.trim().is_empty()) else {
        invalid!(voice => "The voice field is required.");
    };

    if provider.returns_unplayable_audio(&model) {
        invalid!(model => "Browsers can't play the audio from Gemini speech models. Choose another model.");
    }

    Ok((model, voice))
}
