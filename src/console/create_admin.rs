use laravel::console::{Console, command};
use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::validation::Validate;

use crate::models::User;

/// Create an administrator account.
#[command("app:create-admin")]
pub async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Name").required(true).await?;
    let email = console.ask("Email address").required(true).await?;
    let password = console.password("Password").required(true).await?;

    let admin = NewAdmin {
        name,
        email: email.to_lowercase(),
        password: Password::from(password),
    };

    admin.validate().await?;

    create!(User {
        name: &admin.name,
        email: &admin.email,
        password: hash::make(&admin.password).await?,
        is_admin: true,
    })
    .await?;

    console.success(format!("Admin [{}] created.", admin.email));

    Ok(())
}

#[derive(Validate)]
struct NewAdmin {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
}
