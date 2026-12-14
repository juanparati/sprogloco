mod alternative;
mod corrector;
mod fake;
pub mod quota;
mod speech;
mod translation;

pub use alternative::{Alternative, AlternativeFailed, propose};
pub use corrector::{
    AiCorrector, AlternativeRequest, Correction, Corrector, alternative_schema, correction_schema, instructions,
    parse_answer,
};
pub use fake::FakeCorrector;
pub use speech::{SpeechChoice, SpeechFailed, SpeechNotConfigured, speak};
pub use translation::{
    Lookup, Mistake, MistakeCategory, PresentedMistake, PresentedTranslation, Segment, SegmentType, Translation,
    plain_text,
};

use laravel::errors::Status;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{AiSetting, CurrentAiSetting, ProviderKey, User};
use crate::support::SelectOption;

/// The language the user writes their `{braced}` phrases in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
pub enum HelperLanguage {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ro")]
    Romanian,
}

impl HelperLanguage {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Spanish, Self::English, Self::Romanian];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Spanish => "Spanish",
            Self::English => "English",
            Self::Romanian => "Romanian",
        }
    }

    pub fn options() -> Vec<SelectOption<Self>> {
        Self::ALL
            .into_iter()
            .map(|language| SelectOption {
                value: language,
                label: language.label(),
            })
            .collect()
    }
}

/// Thrown when no AI provider has an API key, saved on the AI settings page or in `.env`.
#[derive(Debug, thiserror::Error, Status)]
#[error("AI isn't configured yet. Ask your admin.")]
#[status(503)]
pub struct AiNotConfigured;

/// Thrown when the provider fails or returns an answer without the expected structure.
#[derive(Debug, thiserror::Error, Status)]
#[error("Translation failed, try again.")]
#[status(502)]
pub struct TranslationFailed;

/// Correct a user's text with the provider and model chosen in the AI settings.
///
/// Failures are logged by error type and message only, never with the text, because
/// private texts must not end up in the logs.
pub async fn translate(
    corrector: &dyn Corrector,
    text: &str,
    helper_language: HelperLanguage,
    user: &User,
) -> laravel::Result<Translation> {
    let (setting, api_key) = current_provider().await?;

    quota::translations().consume(user).await?;

    let answer = corrector
        .correct(Correction {
            text: text.to_owned(),
            helper_language,
            explanation_language: user.explanation_language,
            provider: setting.provider,
            model: setting.model.clone(),
            api_key,
        })
        .await
        .map_err(|error| {
            tracing::warn!(
                provider = setting.provider.value(),
                model = %setting.model,
                message = %error,
                "The translation request failed.",
            );

            TranslationFailed
        })?;

    Ok(Translation::from_answer(answer)?)
}

/// The provider, model and key the next AI call should use.
async fn current_provider() -> laravel::Result<(CurrentAiSetting, String)> {
    let keys = ProviderKey::api_keys().await?;

    let Some(setting) = AiSetting::current_with(&keys).await? else {
        return Err(AiNotConfigured.into());
    };

    let Some(api_key) = keys.get(setting.provider.value()).cloned() else {
        return Err(AiNotConfigured.into());
    };

    Ok((setting, api_key))
}
