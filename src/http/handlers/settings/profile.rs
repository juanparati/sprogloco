use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ExplanationLanguage, User};
use crate::support::Toast;

pub async fn edit() -> Page {
    inertia::render(
        "settings/Profile",
        props! { explanationLanguages => ExplanationLanguage::options() },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditedProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
    #[validate(required)]
    pub explanation_language: ExplanationLanguage,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<EditedProfile>,
) -> laravel::Result<Redirect> {
    let email_verified_at = if user.email == form.email {
        user.email_verified_at
    } else {
        None
    };

    update!(user {
        name: form.name,
        email: form.email,
        explanation_language: form.explanation_language,
        email_verified_at,
    })
    .await?;

    inertia::flash("toast", Toast::success("Profile updated."))?;

    Ok(redirect!(edit))
}
