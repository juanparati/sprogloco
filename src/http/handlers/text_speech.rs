use laravel::prelude::*;
use laravel::storage;

use crate::ai::{plain_text, speak};
use crate::http::handlers::speech::mp3;
use crate::models::{Text, TextPolicy, User};

/// Return the audio of a saved text, generating and storing it on first use.
pub async fn store(user: Authenticated<User>, text: Text) -> laravel::Result<Response> {
    user.authorize(TextPolicy::view, &text).await?;

    let path = text.audio_path();

    if storage::exists(&path).await? {
        return Ok(mp3(storage::get(&path).await?.to_vec()));
    }

    let audio = speak(&plain_text(&text.result.corrected_text()), &user, None).await?;

    storage::put(&path, audio.clone()).await?;

    Ok(mp3(audio))
}
