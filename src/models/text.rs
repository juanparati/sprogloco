use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use serde_json::json;

use crate::ai::{HelperLanguage, Translation};
use crate::models::{TextLookup, TextMistake, User};

/// A text the user wrote, together with its latest translation.
#[model]
pub struct Text {
    pub id: u64,
    pub user_id: u64,
    pub title: Option<String>,
    pub helper_language: HelperLanguage,
    pub body: String,
    pub result: Translation,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub mistakes: HasMany<TextMistake>,
    #[has_many]
    pub lookups: HasMany<TextLookup>,
}

impl Text {
    /// The longest text, in characters, that can be translated in one request.
    pub const MAX_LENGTH: usize = 5_000;

    /// The title, or the start of the corrected text when the user gave none.
    pub fn display_title(&self) -> String {
        self.title.clone().unwrap_or_else(|| self.result.excerpt(80))
    }

    /// The directory on the private disk that holds a user's audio files.
    pub fn audio_directory(user_id: u64) -> String {
        format!("speech/{user_id}")
    }

    /// Where the audio of the latest translation is stored on the private disk.
    pub fn audio_path(&self) -> String {
        format!("{}/{}.mp3", Self::audio_directory(self.user_id), self.id)
    }

    /// The name the audio is downloaded as.
    pub fn audio_file_name(&self) -> String {
        let slug = self.display_title().limit_with(40, "").ascii().slug();

        if slug.is_empty() {
            "sprogloco.mp3".to_owned()
        } else {
            format!("sprogloco-{slug}.mp3")
        }
    }

    /// Store the latest translation and add its new mistakes and lookups to the record.
    ///
    /// Audio of the previous version no longer matches the text, so it is deleted.
    ///
    /// The record only grows: a mistake fixed in a later version stays counted, and one
    /// entry per fingerprint keeps the same mistake from counting twice.
    pub async fn save_translation(&mut self, translation: Translation) -> laravel::Result<()> {
        let mistakes: Vec<_> = translation
            .mistakes
            .iter()
            .map(|mistake| {
                (
                    fingerprint([
                        mistake.category.value(),
                        mistake.original.as_str(),
                        mistake.correction.as_str(),
                    ]),
                    mistake,
                )
            })
            .collect();

        let lookups: Vec<_> = translation
            .vocabulary
            .iter()
            .map(|lookup| {
                (
                    fingerprint([lookup.phrase.as_str(), lookup.dictionary_form.as_str()]),
                    lookup,
                )
            })
            .collect();

        db::transaction(async |_tx| {
            update!(self {
                result: translation.clone()
            })
            .await?;

            let recorded = TextMistake::query()
                .filter(TextMistake::text_id.eq(self.id))
                .pluck(TextMistake::fingerprint)
                .await?;

            for (fingerprint, mistake) in &mistakes {
                if recorded.contains(fingerprint) {
                    continue;
                }

                create!(TextMistake {
                    text_id: self.id,
                    category: mistake.category,
                    original: &mistake.original,
                    correction: &mistake.correction,
                    explanation: &mistake.explanation,
                    fingerprint,
                })
                .await?;
            }

            let looked_up = TextLookup::query()
                .filter(TextLookup::text_id.eq(self.id))
                .pluck(TextLookup::fingerprint)
                .await?;

            for (fingerprint, lookup) in &lookups {
                if looked_up.contains(fingerprint) {
                    continue;
                }

                create!(TextLookup {
                    text_id: self.id,
                    phrase: &lookup.phrase,
                    danish: &lookup.danish,
                    dictionary_form: lookup.dictionary_form.trim().to_lowercase(),
                    fingerprint,
                })
                .await?;
            }

            Ok(())
        })
        .await?;

        storage::delete(&self.audio_path()).await
    }
}

/// Build a key that is equal for entries differing only in case or surrounding spaces.
fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    use sha1::{Digest, Sha1};

    let input = parts
        .into_iter()
        .map(|part| part.trim().to_lowercase())
        .collect::<Vec<_>>()
        .join("\0");

    Sha1::digest(input.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Texts are private to their author, admins included. Other users get a 404 so they
/// can't learn that a text exists.
pub struct TextPolicy;

#[policy]
impl TextPolicy {
    pub fn view(user: &User, text: &Text) -> Access {
        Self::owned_by(user, text)
    }

    pub fn update(user: &User, text: &Text) -> Access {
        Self::owned_by(user, text)
    }

    pub fn delete(user: &User, text: &Text) -> Access {
        Self::owned_by(user, text)
    }
}

impl TextPolicy {
    fn owned_by(user: &User, text: &Text) -> Access {
        if text.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Text)]
pub struct TextFactory;

impl TextFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Text> {
        create!(Text {
            user: User::factory(),
            title: None::<String>,
            helper_language: HelperLanguage::Auto,
            body: "Jeg kan lide din {coche rojo}",
            result: Translation::from_answer(json!({
                "segments": [
                    {"text": "Jeg kan lide din ", "type": "unchanged", "original": ""},
                    {"text": "røde bil", "type": "translation", "original": "coche rojo"},
                ],
                "mistakes": [],
                "vocabulary": [
                    {"phrase": "coche rojo", "danish": "røde bil", "dictionary_form": "rød bil"},
                ],
            }))
            .expect("the factory's answer is well formed"),
        })
    }
}
