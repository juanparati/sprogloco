use std::collections::HashMap;

use laravel::crypt;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::ai_settings;
use crate::models::{AiProvider, ProviderKey};
use crate::support::Toast;

#[laravel::input]
#[validate(authenticated)]
pub struct EditedKeys {
    #[validate(required)]
    pub keys: HashMap<String, Option<String>>,
}

/// Save the API keys that were typed in. Empty fields keep the saved key.
pub async fn update(Valid(form): Valid<EditedKeys>) -> laravel::Result<Redirect> {
    let known: Vec<&str> = ProviderKey::providers()
        .into_iter()
        .map(|(provider, _)| provider)
        .collect();

    if form.keys.keys().any(|provider| !known.contains(&provider.as_str()))
        || form
            .keys
            .values()
            .any(|key| key.as_ref().is_some_and(|key| key.chars().count() > 500))
    {
        invalid!(keys => "The keys field is invalid.");
    }

    let mut saved = ProviderKey::by_provider().await?;

    for (provider, key) in &form.keys {
        let Some(key) = key.as_ref().map(|key| key.trim()).filter(|key| !key.is_empty()) else {
            continue;
        };

        let key = crypt::encrypt_string(key)?;

        match saved.remove(provider) {
            Some(mut existing) => {
                update!(existing { key }).await?;
            }
            None => {
                create!(ProviderKey { provider, key }).await?;
            }
        }
    }

    inertia::flash("toast", Toast::success("API keys saved."))?;

    Ok(redirect!(ai_settings::edit))
}

/// Remove a saved API key, so the provider falls back to the key in `.env`, if any.
pub async fn destroy(Params(provider): Params<AiProvider>) -> laravel::Result<Redirect> {
    ProviderKey::query()
        .filter(ProviderKey::provider.eq(provider.value()))
        .delete()
        .await?;

    inertia::flash("toast", Toast::success("API key removed."))?;

    Ok(redirect!(ai_settings::edit))
}
