use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::ai::MistakeCategory;
use crate::models::{Text, TextLookup, TextMistake, TextMistakePolicy, User};
use crate::support::Toast;

/// Below this many texts the counts come with a note that patterns can't be trusted yet.
const MINIMUM_TEXTS: usize = 5;

/// How many examples each category shows.
const EXAMPLES: usize = 3;

#[laravel::query]
pub struct Period {
    #[default]
    pub period: Span,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize, Enum)]
pub enum Span {
    #[default]
    #[serde(rename = "last-90-days")]
    Last90Days,
    #[serde(rename = "all-time")]
    AllTime,
}

/// Show the user's most frequent mistakes and lookups, counted from stored records.
pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Period>) -> laravel::Result<Page> {
    let since = match filters.period {
        Span::Last90Days => Some(laravel::now().minus(90.days()).timestamp()),
        Span::AllTime => None,
    };

    let own_texts = Text::query().filter(Text::user_id.eq(user.id)).select_column(Text::id);

    let text_count = Text::query()
        .filter(Text::user_id.eq(user.id))
        .when_some(since, |query, since| query.filter(Text::updated_at.ge(since)))
        .count()
        .await?;

    let mistakes = TextMistake::query()
        .filter(TextMistake::text_id.is_in(own_texts.clone()))
        .when_some(since, |query, since| query.filter(TextMistake::created_at.ge(since)))
        .order_by(TextMistake::created_at.desc())
        .order_by(TextMistake::id.desc())
        .get()
        .await?;

    let lookups = TextLookup::query()
        .filter(TextLookup::text_id.is_in(own_texts))
        .when_some(since, |query, since| query.filter(TextLookup::created_at.ge(since)))
        .order_by(TextLookup::created_at.desc())
        .order_by(TextLookup::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "common-mistakes/Index",
        props! {
            period => filters.period,
            textCount => text_count,
            minimumTexts => MINIMUM_TEXTS,
            grammar => group_by_category(mistakes),
            vocabulary => group_by_dictionary_form(lookups),
        },
    ))
}

/// Remove a mistake from the user's Common Mistakes.
pub async fn destroy(user: Authenticated<User>, mistake: TextMistake) -> laravel::Result<Redirect> {
    user.authorize(TextMistakePolicy::delete, &mistake).await?;

    mistake.delete().await?;

    inertia::flash("toast", Toast::success("Mistake deleted."))?;

    Ok(Redirect::back())
}

#[derive(Serialize)]
struct Category {
    category: &'static str,
    label: &'static str,
    count: usize,
    examples: Vec<Example>,
}

#[derive(Serialize)]
struct Example {
    id: u64,
    original: String,
    correction: String,
    explanation: String,
}

#[derive(Serialize)]
struct Vocabulary {
    dictionary_form: String,
    phrases: Vec<String>,
    count: usize,
    last_looked_up_at: Timestamp,
}

/// Count the mistakes per category, most frequent first, with the latest examples.
fn group_by_category(mistakes: Vec<TextMistake>) -> Vec<Category> {
    let mut categories: Vec<Category> = Vec::new();
    let mut positions: HashMap<MistakeCategory, usize> = HashMap::new();

    for mistake in mistakes {
        let position = *positions.entry(mistake.category).or_insert_with(|| {
            categories.push(Category {
                category: mistake.category.value(),
                label: mistake.category.label(),
                count: 0,
                examples: Vec::new(),
            });

            categories.len() - 1
        });

        let category = &mut categories[position];

        category.count += 1;

        if category.examples.len() < EXAMPLES {
            category.examples.push(Example {
                id: mistake.id,
                original: mistake.original,
                correction: mistake.correction,
                explanation: mistake.explanation,
            });
        }
    }

    categories.sort_by_key(|category| std::cmp::Reverse(category.count));

    categories
}

/// Group the lookups by Danish dictionary form, most frequent first.
fn group_by_dictionary_form(lookups: Vec<TextLookup>) -> Vec<Vocabulary> {
    let mut forms: Vec<Vocabulary> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();

    for lookup in lookups {
        let position = *positions.entry(lookup.dictionary_form.clone()).or_insert_with(|| {
            forms.push(Vocabulary {
                dictionary_form: lookup.dictionary_form.clone(),
                phrases: Vec::new(),
                count: 0,
                last_looked_up_at: lookup.created_at,
            });

            forms.len() - 1
        });

        let form = &mut forms[position];

        form.count += 1;

        if !form
            .phrases
            .iter()
            .any(|phrase| phrase.to_lowercase() == lookup.phrase.to_lowercase())
        {
            form.phrases.push(lookup.phrase);
        }
    }

    forms.sort_by_key(|form| std::cmp::Reverse(form.count));

    forms
}
