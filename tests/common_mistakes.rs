use app::ai::MistakeCategory;
use app::http::handlers::common_mistakes;
use app::models::{Text, TextLookup, TextMistake, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let mistake = create!(TextMistake::factory() {}).await?;

    app.get("/common-mistakes").await.assert_redirect_to("/login");

    app.delete(&route!(common_mistakes::destroy, &mistake)?)
        .await
        .assert_redirect_to("/login");

    app.assert_model_exists(&mistake).await;

    Ok(())
}

#[laravel::test]
async fn it_counts_mistakes_per_category_most_frequent_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    TextMistake::factory()
        .count(2)
        .for_(TextMistake::text, &text)
        .state(|mistake, _| mistake.category(MistakeCategory::NounGender))
        .create()
        .await?;
    TextMistake::factory()
        .count(3)
        .for_(TextMistake::text, &text)
        .state(|mistake, _| mistake.category(MistakeCategory::WordOrder))
        .create()
        .await?;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("common-mistakes/Index")
        .has_count("grammar", 2)
        .equals("grammar.0.category", "word_order")
        .equals("grammar.0.label", "Word order")
        .equals("grammar.0.count", 3)
        .equals("grammar.1.category", "noun_gender")
        .equals("grammar.1.count", 2);

    Ok(())
}

#[laravel::test]
async fn it_shows_the_three_latest_examples_per_category(app: Application) -> laravel::Result<()> {
    app.freeze_time();

    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;

    for (days_ago, original) in [(4, "first"), (3, "second"), (2, "third"), (1, "fourth")] {
        create!(TextMistake::factory() {
            text: &text,
            original: original,
            created_at: laravel::now().minus(days_ago.days()),
        })
        .await?;
    }

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("grammar.0.count", 4)
        .has_count("grammar.0.examples", 3)
        .equals("grammar.0.examples.0.original", "fourth")
        .equals("grammar.0.examples.2.original", "second")
        // The delete button sends this id back...
        .has("grammar.0.examples.0.id");

    Ok(())
}

#[laravel::test]
async fn it_only_counts_the_users_own_texts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(TextMistake::factory() {}).await?;
    create!(TextLookup::factory() {}).await?;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("textCount", 0)
        .equals("grammar", json!([]))
        .equals("vocabulary", json!([]));

    Ok(())
}

#[laravel::test]
async fn it_groups_lookups_by_danish_dictionary_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;
    let other = create!(Text::factory() { user: &user }).await?;

    create!(TextLookup::factory() { text: &text, phrase: "rojo", dictionary_form: "rød" }).await?;
    create!(TextLookup::factory() { text: &other, phrase: "red", dictionary_form: "rød" }).await?;
    create!(TextLookup::factory() { text: &other, phrase: "visite", dictionary_form: "besøge" }).await?;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("vocabulary", 2)
        .equals("vocabulary.0.dictionary_form", "rød")
        .equals("vocabulary.0.count", 2)
        .equals("vocabulary.0.phrases", json!(["red", "rojo"]))
        .equals("vocabulary.1.dictionary_form", "besøge")
        .equals("vocabulary.1.count", 1);

    Ok(())
}

#[laravel::test]
async fn it_shows_the_last_90_days_by_default_and_everything_on_request(app: Application) -> laravel::Result<()> {
    app.freeze_time();

    let user = User::factory().create().await?;
    let old = create!(Text::factory() {
        user: &user,
        updated_at: laravel::now().minus(120.days()),
    })
    .await?;
    let recent = create!(Text::factory() {
        user: &user,
        updated_at: laravel::now().minus(10.days()),
    })
    .await?;

    create!(TextMistake::factory() { text: &old, created_at: laravel::now().minus(120.days()) }).await?;
    create!(TextMistake::factory() { text: &recent, created_at: laravel::now().minus(10.days()) }).await?;
    create!(TextLookup::factory() { text: &old, created_at: laravel::now().minus(120.days()) }).await?;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period", "last-90-days")
        .equals("textCount", 1)
        .equals("grammar.0.count", 1)
        .equals("vocabulary", json!([]));

    app.get("/common-mistakes?period=all-time")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period", "all-time")
        .equals("textCount", 2)
        .equals("grammar.0.count", 2)
        .has_count("vocabulary", 1);

    Ok(())
}

#[laravel::test]
async fn it_tells_how_many_texts_are_needed_before_patterns_mean_something(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("minimumTexts", 5);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_a_mistake_so_it_no_longer_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let text = create!(Text::factory() { user: &user }).await?;
    let mistake = create!(TextMistake::factory() { text: &text, original: "deleted" }).await?;
    create!(TextMistake::factory() { text: &text, original: "kept" }).await?;

    app.delete(&route!(common_mistakes::destroy, &mistake)?)
        .acting_as(&user)
        .from("/common-mistakes?period=all-time")
        .await
        .assert_redirect_to("/common-mistakes?period=all-time");

    app.assert_model_missing(&mistake).await;

    app.get("/common-mistakes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("grammar.0.count", 1)
        .has_count("grammar.0.examples", 1)
        .equals("grammar.0.examples.0.original", "kept");

    Ok(())
}

#[laravel::test]
async fn mistakes_of_other_users_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mistake = create!(TextMistake::factory() {}).await?;

    app.delete(&route!(common_mistakes::destroy, &mistake)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&mistake).await;

    Ok(())
}
