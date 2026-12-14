use laravel::errors::Status;
use laravel::http::client;
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::ai::quota;
use crate::models::{ProviderKey, SpeechProvider, SpeechSetting, User};

/// The provider, model and voice one request speaks with.
#[derive(Clone, Debug)]
pub struct SpeechChoice {
    pub provider: SpeechProvider,
    pub model: String,
    pub voice: String,
}

impl From<SpeechSetting> for SpeechChoice {
    fn from(setting: SpeechSetting) -> Self {
        Self {
            provider: setting.provider,
            model: setting.model,
            voice: setting.voice,
        }
    }
}

/// How long to wait for the provider, below the 120 seconds a speech request may run.
const TIMEOUT_SECONDS: i64 = 90;

/// Thrown when text-to-speech is off or its provider has no API key.
#[derive(Debug, thiserror::Error, Status)]
#[error("Text-to-speech isn't configured. Ask your admin.")]
#[status(503)]
pub struct SpeechNotConfigured;

/// Thrown when the speech provider fails or returns audio a browser can't play.
#[derive(Debug, thiserror::Error, Status)]
#[error("Couldn't create the audio, try again.")]
#[status(502)]
pub struct SpeechFailed;

/// Read a text aloud and return the MP3 bytes.
///
/// Uses the saved text-to-speech setting unless another one is given, as the admin's
/// "Try it" button does. Every request that reaches the provider counts toward the
/// user's quota. Failures are logged without the text, which may be private.
pub async fn speak(text: &str, user: &User, choice: Option<SpeechChoice>) -> laravel::Result<Vec<u8>> {
    let setting = match choice {
        Some(choice) => choice,
        None => SpeechSetting::current().await?.ok_or(SpeechNotConfigured)?.into(),
    };

    let Some(api_key) = ProviderKey::api_keys().await?.get(setting.provider.value()).cloned() else {
        return Err(SpeechNotConfigured.into());
    };

    quota::speech().consume(user).await?;

    let audio = generate(text, &setting, &api_key).await.map_err(|error| {
        tracing::warn!(
            provider = setting.provider.value(),
            model = %setting.model,
            message = %error,
            "The speech request failed.",
        );

        SpeechFailed
    })?;

    Ok(audio)
}

/// Ask the provider for the audio, failing when it answers with anything but MP3.
async fn generate(text: &str, setting: &SpeechChoice, api_key: &str) -> laravel::Result<Vec<u8>> {
    let request = match setting.provider {
        SpeechProvider::OpenRouter => client::post("https://openrouter.ai/api/v1/audio/speech")
            .token(api_key)
            .json(json!({
                "model": setting.model,
                "input": text,
                "voice": setting.voice,
                "response_format": "mp3",
                "speed": 1.0,
            })),
        SpeechProvider::ElevenLabs => {
            client::post(format!("https://api.elevenlabs.io/v1/text-to-speech/{}", setting.voice,))
                .header("xi-api-key", api_key)
                .json(json!({
                    "model_id": setting.model,
                    "text": text,
                }))
        }
    };

    let response = task::timeout(TIMEOUT_SECONDS.seconds(), request)
        .await??
        .ensure_successful()?;

    let content_type = response.header("content-type").unwrap_or_default().to_owned();

    if !content_type.is_empty() && !content_type.starts_with("audio/mpeg") {
        tracing::warn!(
            mime = %content_type,
            "The speech provider returned audio that is not MP3.",
        );

        return Err(SpeechFailed.into());
    }

    Ok(response.bytes().to_vec())
}
