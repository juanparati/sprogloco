use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::ai::MistakeCategory;
use crate::models::{Text, User};

/// A mistake recorded once per text, for the Common Mistakes page.
#[model]
pub struct TextMistake {
    pub id: u64,
    pub text_id: u64,
    pub category: MistakeCategory,
    pub original: String,
    pub correction: String,
    pub explanation: String,
    pub fingerprint: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub text: BelongsTo<Text>,
}

/// Mistakes are as private as the texts they were made in.
pub struct TextMistakePolicy;

#[policy]
impl TextMistakePolicy {
    pub async fn delete(user: &User, mistake: &TextMistake) -> laravel::Result<Access> {
        let own = Text::query()
            .filter(Text::id.eq(mistake.text_id))
            .filter(Text::user_id.eq(user.id))
            .exists()
            .await?;

        Ok(if own {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}

#[factory(TextMistake)]
pub struct TextMistakeFactory;

impl TextMistakeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TextMistake> {
        create!(TextMistake {
            text: Text::factory(),
            category: MistakeCategory::WordOrder,
            original: "I går jeg besøgte",
            correction: "I går besøgte jeg",
            explanation: "In a Danish main clause the verb comes second.",
            fingerprint: fake.uuid().to_string(),
        })
    }
}
