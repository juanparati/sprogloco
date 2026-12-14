use laravel::hash::{self, Password};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::models::{ExplanationLanguage, Text, User, UserPolicy};
use crate::support::Toast;

pub async fn index() -> laravel::Result<Page> {
    let users = User::query().order_by(User::name).order_by(User::id).get().await?;

    Ok(inertia::render(
        "users/Index",
        props! {
            users,
            explanationLanguages => ExplanationLanguage::options(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
    #[serde(default)]
    pub is_admin: bool,
    #[validate(required)]
    pub explanation_language: ExplanationLanguage,
}

pub async fn store(Valid(form): Valid<NewUser>) -> laravel::Result<Redirect> {
    create!(User {
        name: form.name,
        email: form.email,
        password: hash::make(&form.password).await?,
        is_admin: form.is_admin,
        explanation_language: form.explanation_language,
    })
    .await?;

    inertia::flash("toast", Toast::success("User created."))?;

    Ok(redirect!(index))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditedUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        email,
        max_length(255),
        unique(User::email, ignore = route("user"))
    )]
    pub email: String,
    #[validate(password)]
    pub password: Option<Password>,
    #[serde(default)]
    pub is_admin: bool,
    #[validate(required)]
    pub explanation_language: ExplanationLanguage,
}

/// Update the given user. A blank password keeps the current one.
pub async fn update(
    actor: Authenticated<User>,
    mut user: User,
    Valid(form): Valid<EditedUser>,
) -> laravel::Result<Redirect> {
    if actor.id == user.id && !form.is_admin {
        invalid!(is_admin => "You can't remove your own admin rights.");
    }

    update!(user {
        name: form.name,
        email: form.email,
        is_admin: form.is_admin,
        explanation_language: form.explanation_language,
    })
    .await?;

    if let Some(password) = &form.password {
        let hashed = hash::make(password).await?;

        update!(user { password: hashed }).await?;
    }

    inertia::flash("toast", Toast::success("User updated."))?;

    Ok(redirect!(index))
}

/// Delete the given user together with all their texts.
pub async fn destroy(actor: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

    let audio = Text::audio_directory(user.id);

    // The texts go through a database cascade, so their audio is deleted here...
    user.delete().await?;

    storage::delete_directory(&audio).await?;

    inertia::flash("toast", Toast::success("User deleted."))?;

    Ok(redirect!(index))
}
