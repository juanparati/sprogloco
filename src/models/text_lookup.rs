use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Text;

/// A word or phrase the user wrote in braces, recorded once per text.
#[model]
pub struct TextLookup {
    pub id: u64,
    pub text_id: u64,
    pub phrase: String,
    pub danish: String,
    pub dictionary_form: String,
    pub fingerprint: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub text: BelongsTo<Text>,
}

#[factory(TextLookup)]
pub struct TextLookupFactory;

impl TextLookupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TextLookup> {
        create!(TextLookup {
            text: Text::factory(),
            phrase: "visite",
            danish: "besøgte",
            dictionary_form: "besøge",
            fingerprint: fake.uuid().to_string(),
        })
    }
}
