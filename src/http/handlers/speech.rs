use laravel::prelude::*;

use crate::ai::{plain_text, speak};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct SpokenText {
    /// 10,000 characters is the most the speech models accept in one request.
    #[validate(required, max_length(10000))]
    pub text: String,
}

/// Read a private text's corrected text aloud without storing anything.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SpokenText>,
) -> laravel::Result<Response> {
    let audio = speak(&plain_text(&form.text), &user, None).await?;

    Ok(mp3(audio))
}

/// The audio, which the browser keeps only while the page is open.
pub fn mp3(audio: Vec<u8>) -> Response {
    Response::new(audio)
        .with_header("content-type", "audio/mpeg")
        .with_header("cache-control", "private, no-store")
}
