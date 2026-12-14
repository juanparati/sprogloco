use std::collections::HashMap;

use laravel::crypt;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::config::ai::Ai;
use crate::models::{AiProvider, SpeechProvider};

/// An AI provider API key saved on the AI settings page. It takes priority over the key
/// in `.env` and is encrypted with `APP_KEY`.
///
/// The ciphertext is stored in a plain column and decrypted row by row, so one key that
/// no longer decrypts can't take down the settings page or the keys of other providers.
#[model]
pub struct ProviderKey {
    pub id: u64,
    pub provider: String,
    #[serde(skip)]
    pub key: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProviderKey {
    /// The providers a key can be saved for, in the order the settings page lists them.
    ///
    /// OpenRouter is used for both translation and text-to-speech but has one key.
    pub fn providers() -> Vec<(&'static str, &'static str)> {
        let mut providers: Vec<(&'static str, &'static str)> = AiProvider::ALL
            .into_iter()
            .map(|provider| (provider.value(), provider.label()))
            .collect();

        for provider in SpeechProvider::ALL {
            if !providers.iter().any(|(value, _)| *value == provider.value()) {
                providers.push((provider.value(), provider.label()));
            }
        }

        providers
    }

    /// Every usable API key by provider: the ones saved here, then the `.env` fallbacks.
    pub async fn api_keys() -> laravel::Result<HashMap<String, String>> {
        let mut keys: HashMap<String, String> = laravel::config()
            .section::<Ai>()
            .keys()
            .into_iter()
            .map(|(provider, key)| (provider.to_owned(), key))
            .collect();

        for saved in Self::query().get().await? {
            match saved.decrypted() {
                Some(key) => {
                    keys.insert(saved.provider, key);
                }
                None => tracing::warn!(
                    provider = %saved.provider,
                    "A saved API key could not be decrypted, so the .env key is used.",
                ),
            }
        }

        Ok(keys)
    }

    /// The saved rows by provider.
    pub async fn by_provider() -> laravel::Result<HashMap<String, Self>> {
        Ok(Self::query()
            .get()
            .await?
            .into_iter()
            .map(|key| (key.provider.clone(), key))
            .collect())
    }

    pub fn decrypted(&self) -> Option<String> {
        crypt::decrypt_string(&self.key).ok()
    }

    /// The key with all but its last four characters hidden.
    pub fn masked(&self) -> Option<String> {
        self.decrypted().map(|key| {
            format!(
                "••••{}",
                key.chars()
                    .rev()
                    .take(4)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<String>()
            )
        })
    }
}
