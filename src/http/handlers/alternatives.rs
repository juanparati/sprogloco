use laravel::prelude::*;

use crate::ai::{Alternative, Corrector, propose};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProposedText {
    /// The corrected text as the result panel shows it, so saved, new and private texts
    /// all ask the same way and nothing has to be stored.
    #[validate(required, max_length(5000))]
    pub text: String,
}

/// Propose one alternative way to say a corrected text.
pub async fn store(
    corrector: Inject<dyn Corrector>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ProposedText>,
) -> laravel::Result<Json<Alternative>> {
    let alternative = propose(&*corrector, &form.text, &user).await?;

    Ok(Json(alternative))
}
