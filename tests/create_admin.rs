use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_an_admin_from_the_answers(app: Application) -> laravel::Result<()> {
    app.command("app:create-admin")
        .expects_question("Name", "Ada Admin")
        .expects_question("Email address", "Ada@Example.com")
        .expects_password("Password", "a-secret-password")
        .await
        .assert_successful();

    let admin = User::query().sole().await?;

    assert_eq!(admin.name, "Ada Admin");
    assert_eq!(admin.email, "ada@example.com");
    assert!(admin.is_admin);
    assert!(hash::check("a-secret-password", &admin.password).await);

    Ok(())
}
