use app::ai::quota::{self, LIMIT};
use app::models::User;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn it_allows_60_translations_within_an_hour(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..LIMIT {
        quota::translations().consume(&user).await?;
    }

    assert!(quota::translations().consume(&user).await.is_err());

    Ok(())
}

#[laravel::test]
async fn the_hour_rolls_so_the_oldest_translation_frees_up_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.freeze_time();
    quota::translations().consume(&user).await?;

    app.travel(30.minutes());
    for _ in 0..LIMIT - 1 {
        quota::translations().consume(&user).await?;
    }

    app.travel(15.minutes());
    let error = quota::translations()
        .consume(&user)
        .await
        .expect_err("the quota is used up");

    assert!(
        error
            .to_string()
            .contains("You've reached 60 translations this hour. Try again in 15 minutes."),
        "{error}",
    );

    app.travel(901.seconds());
    quota::translations().consume(&user).await?;

    assert!(quota::translations().consume(&user).await.is_err());

    Ok(())
}

#[laravel::test]
async fn each_user_has_their_own_quota(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    for _ in 0..LIMIT {
        quota::translations().consume(&user).await?;
    }

    quota::translations().consume(&other).await?;

    assert!(quota::translations().consume(&user).await.is_err());

    Ok(())
}
