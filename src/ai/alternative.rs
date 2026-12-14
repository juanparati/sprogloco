use laravel::errors::Status;
use serde::{Deserialize, Serialize};

use crate::ai::{AlternativeRequest, Corrector, current_provider, parse_answer, quota};
use crate::models::User;

/// Another way to say the same thing, with a note on what it does differently.
#[derive(Debug, Deserialize, Serialize)]
pub struct Alternative {
    pub alternative: String,
    pub note: String,
}

/// Thrown when the provider fails or returns an answer without the expected structure.
#[derive(Debug, thiserror::Error, Status)]
#[error("Couldn't propose an alternative, try again.")]
#[status(502)]
pub struct AlternativeFailed;

/// Ask the AI for one alternative way to say a corrected text, keeping its meaning.
///
/// Nothing is stored: the proposal lives only in the answer. Failures are logged by error
/// type and message only, never with the text, because private texts come through here too.
pub async fn propose(corrector: &dyn Corrector, text: &str, user: &User) -> laravel::Result<Alternative> {
    let (setting, api_key) = current_provider().await?;

    quota::alternatives().consume(user).await?;

    let answer = corrector
        .propose(AlternativeRequest {
            text: text.to_owned(),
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
                "The request for an alternative failed.",
            );

            AlternativeFailed
        })?;

    serde_json::from_value(parse_answer(answer.to_string())?).map_err(|error| {
        tracing::warn!(
            field = %error,
            "The alternative had an unexpected structure.",
        );

        AlternativeFailed.into()
    })
}
