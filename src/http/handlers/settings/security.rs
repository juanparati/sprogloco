use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::support::{Toast, password_rules_attribute};

pub async fn edit() -> Page {
    inertia::render(
        "settings/Security",
        props! { passwordRules => password_rules_attribute() },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash("toast", Toast::success("Password updated."))?;

    Ok(Redirect::back())
}
