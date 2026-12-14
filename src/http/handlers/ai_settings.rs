use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::models::{AiProvider, AiSetting, ProviderKey, SpeechProvider, SpeechSetting};
use crate::support::Toast;

/// Show the AI provider and model settings, and where each API key comes from.
pub async fn edit() -> laravel::Result<Page> {
    let keys = ProviderKey::api_keys().await?;
    let saved_keys = ProviderKey::by_provider().await?;

    let providers: Vec<_> = AiProvider::ALL
        .into_iter()
        .map(|provider| ProviderSummary {
            value: provider.value(),
            label: provider.label(),
            configured: keys.contains_key(provider.value()),
            default_model: provider.default_model(),
        })
        .collect();

    let provider_keys: Vec<_> = ProviderKey::providers()
        .into_iter()
        .map(|(provider, label)| {
            let saved = saved_keys.get(provider);

            ProviderKeySummary {
                value: provider,
                label,
                source: match (saved, keys.contains_key(provider)) {
                    (Some(_), _) => Some("page"),
                    (None, true) => Some("env"),
                    (None, false) => None,
                },
                masked: saved.map(|key| key.masked().unwrap_or_else(|| "Unreadable, save it again".to_owned())),
            }
        })
        .collect();

    let speech_providers: Vec<_> = SpeechProvider::ALL
        .into_iter()
        .map(|provider| SpeechProviderSummary {
            value: provider.value(),
            label: provider.label(),
            configured: keys.contains_key(provider.value()),
            default_model: provider.default_model(),
            default_voice: provider.default_voice(),
        })
        .collect();

    Ok(inertia::render(
        "ai-settings/Edit",
        props! {
            providers,
            current => AiSetting::current_with(&keys).await?,
            speechProviders => speech_providers,
            speech => SpeechSetting::query().first().await?.map(|setting| json!({
                "provider": setting.provider,
                "model": setting.model,
                "voice": setting.voice,
            })),
            providerKeys => provider_keys,
        },
    ))
}

/// A provider the admin can pick for translations.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderSummary {
    value: &'static str,
    label: &'static str,
    configured: bool,
    default_model: &'static str,
}

/// A provider the admin can pick for text-to-speech.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SpeechProviderSummary {
    value: &'static str,
    label: &'static str,
    configured: bool,
    default_model: &'static str,
    default_voice: &'static str,
}

/// Where a provider's API key comes from, without revealing any key.
#[derive(Serialize)]
struct ProviderKeySummary {
    value: &'static str,
    label: &'static str,
    source: Option<&'static str>,
    masked: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditedAiSettings {
    #[validate(required)]
    pub provider: AiProvider,
    #[validate(required, max_length(255))]
    pub model: String,
}

/// Save the provider and model every translation uses.
pub async fn update(Valid(form): Valid<EditedAiSettings>) -> laravel::Result<Redirect> {
    if !ProviderKey::api_keys().await?.contains_key(form.provider.value()) {
        invalid!(provider => "Add this provider's API key in the API keys tab first.");
    }

    match AiSetting::query().first().await? {
        Some(mut setting) => {
            update!(setting {
                provider: form.provider,
                model: form.model
            })
            .await?;
        }
        None => {
            create!(AiSetting {
                provider: form.provider,
                model: form.model
            })
            .await?;
        }
    }

    inertia::flash("toast", Toast::success("AI settings saved."))?;

    Ok(redirect!(edit))
}
