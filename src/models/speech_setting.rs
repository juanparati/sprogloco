use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ProviderKey;

/// The provider, model and voice used to read texts aloud. The table holds at most one
/// row, and no row means text-to-speech is off.
#[model]
pub struct SpeechSetting {
    pub id: u64,
    pub provider: SpeechProvider,
    pub model: String,
    pub voice: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
pub enum SpeechProvider {
    #[serde(rename = "openrouter")]
    OpenRouter,
    #[serde(rename = "eleven")]
    ElevenLabs,
}

impl SpeechSetting {
    /// The setting to read texts aloud with, or `None` when text-to-speech is off or
    /// the chosen provider's API key has been removed.
    pub async fn current() -> laravel::Result<Option<Self>> {
        let Some(saved) = Self::query().first().await? else {
            return Ok(None);
        };

        let keys = ProviderKey::api_keys().await?;

        Ok(keys.contains_key(saved.provider.value()).then_some(saved))
    }
}

impl SpeechProvider {
    pub const ALL: [Self; 2] = [Self::OpenRouter, Self::ElevenLabs];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenRouter => "OpenRouter",
            Self::ElevenLabs => "ElevenLabs",
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            Self::OpenRouter => "openrouter",
            Self::ElevenLabs => "eleven",
        }
    }

    /// The speech model suggested for the provider.
    pub fn default_model(self) -> &'static str {
        match self {
            Self::OpenRouter => "mistralai/voxtral-mini-tts-3-0",
            Self::ElevenLabs => "eleven_multilingual_v2",
        }
    }

    /// The voice suggested for the provider's default model: Mistral's preset "Jane" on
    /// OpenRouter and Matilda on ElevenLabs.
    pub fn default_voice(self) -> &'static str {
        match self {
            Self::OpenRouter => "gb_jane_neutral",
            Self::ElevenLabs => "XrExE9yKIg1WjnnlVkGX",
        }
    }

    /// Whether the model returns audio that browsers can't play.
    ///
    /// Through OpenRouter, Gemini speech models answer with raw PCM instead of MP3.
    pub fn returns_unplayable_audio(self, model: &str) -> bool {
        self == Self::OpenRouter && model.contains("gemini") && model.contains("tts")
    }
}
