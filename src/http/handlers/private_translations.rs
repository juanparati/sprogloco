use laravel::prelude::*;
use serde_json::json;

use crate::ai::{Corrector, translate};
use crate::http::handlers::texts::TranslateText;
use crate::models::User;

/// Translate a private text without storing anything.
///
/// This is a JSON endpoint so the text never passes through the session, as it would
/// with a redirect that flashes old input.
pub async fn store(
    corrector: Inject<dyn Corrector>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TranslateText>,
) -> laravel::Result<Json<serde_json::Value>> {
    let translation = translate(&*corrector, &form.body, form.helper_language, &user).await?;

    Ok(Json(json!({ "translation": translation.to_presentation() })))
}
