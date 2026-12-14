use std::collections::HashMap;

use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ProviderKey;

/// The provider and model every translation uses. The table holds at most one row.
#[model]
pub struct AiSetting {
    pub id: u64,
    pub provider: AiProvider,
    pub model: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    Anthropic,
    OpenRouter,
    #[serde(rename = "openai")]
    OpenAi,
    Gemini,
}

/// The provider and model translations should use right now.
#[derive(Debug, Serialize)]
pub struct CurrentAiSetting {
    pub provider: AiProvider,
    pub model: String,
    pub saved: bool,
}

impl AiSetting {
    /// Get the provider and model translations should use right now.
    ///
    /// The saved choice wins while its API key is still present. Otherwise the first
    /// provider with a key is used with its default model, so the app works before an
    /// admin visits the settings page. Returns `None` when no provider has a key.
    pub async fn current() -> laravel::Result<Option<CurrentAiSetting>> {
        Self::current_with(&ProviderKey::api_keys().await?).await
    }

    /// The same choice, for a caller that already looked the API keys up.
    pub async fn current_with(keys: &HashMap<String, String>) -> laravel::Result<Option<CurrentAiSetting>> {
        let saved = Self::query().first().await?;

        if let Some(saved) = saved
            && keys.contains_key(saved.provider.value())
        {
            return Ok(Some(CurrentAiSetting {
                provider: saved.provider,
                model: saved.model,
                saved: true,
            }));
        }

        Ok(AiProvider::ALL
            .into_iter()
            .find(|provider| keys.contains_key(provider.value()))
            .map(|provider| CurrentAiSetting {
                provider,
                model: provider.default_model().to_owned(),
                saved: false,
            }))
    }
}

impl AiProvider {
    pub const ALL: [Self; 4] = [Self::Anthropic, Self::OpenRouter, Self::OpenAi, Self::Gemini];

    pub fn label(self) -> &'static str {
        match self {
            Self::Anthropic => "Anthropic",
            Self::OpenRouter => "OpenRouter",
            Self::OpenAi => "OpenAI",
            Self::Gemini => "Google Gemini",
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenRouter => "openrouter",
            Self::OpenAi => "openai",
            Self::Gemini => "gemini",
        }
    }

    /// The model suggested for the provider when the admin hasn't picked one.
    pub fn default_model(self) -> &'static str {
        match self {
            Self::Anthropic => "claude-sonnet-5",
            Self::OpenRouter => "anthropic/claude-sonnet-5",
            Self::OpenAi => "gpt-6.1-sol",
            Self::Gemini => "gemini-3.8-flash",
        }
    }
}
