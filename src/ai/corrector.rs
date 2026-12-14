use aisdk::core::capabilities::{StructuredOutputSupport, TextInputSupport};
use aisdk::core::{DynamicModel, LanguageModel, LanguageModelRequest};
use aisdk::providers::anthropic::Anthropic;
use aisdk::providers::google::Google;
use aisdk::providers::openai::OpenAI;
use aisdk::providers::openrouter::Openrouter;
use async_trait::async_trait;
use laravel::container::singleton;
use laravel::task;
use laravel::time::ToSpan;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde_json::json;
use std::borrow::Cow;

use crate::ai::{HelperLanguage, MistakeCategory, SegmentType};
use crate::models::{AiProvider, ExplanationLanguage};

/// How long to wait for the provider, below the 120 seconds a translate request may run.
const TIMEOUT_SECONDS: i64 = 90;

/// Room for a 5,000-character text plus its explanations.
const MAX_OUTPUT_TOKENS: u32 = 16_000;

/// What the AI is asked to correct, and who to ask.
#[derive(Debug)]
pub struct Correction {
    pub text: String,
    pub helper_language: HelperLanguage,
    pub explanation_language: ExplanationLanguage,
    pub provider: AiProvider,
    pub model: String,
    pub api_key: String,
}

/// What the AI is asked to rephrase, and who to ask.
#[derive(Debug)]
pub struct AlternativeRequest {
    pub text: String,
    pub explanation_language: ExplanationLanguage,
    pub provider: AiProvider,
    pub model: String,
    pub api_key: String,
}

/// The boundary between the application and the AI provider: it corrects a learner's
/// Danish text, translating the {braced} helper-language phrases, and rephrases a
/// corrected text without changing what it means.
#[async_trait]
pub trait Corrector: Send + Sync {
    /// Ask the model for its structured answer. The caller validates what comes back.
    async fn correct(&self, correction: Correction) -> laravel::Result<serde_json::Value>;

    /// Ask the model for one alternative way to say the same thing.
    async fn propose(&self, request: AlternativeRequest) -> laravel::Result<serde_json::Value>;
}

pub struct AiCorrector;

#[singleton(as = dyn Corrector)]
async fn corrector() -> laravel::Result<AiCorrector> {
    Ok(AiCorrector)
}

#[async_trait]
impl Corrector for AiCorrector {
    async fn correct(&self, correction: Correction) -> laravel::Result<serde_json::Value> {
        ask::<CorrectedText>(Ask {
            instructions: instructions(correction.helper_language, correction.explanation_language),
            text: correction.text,
            provider: correction.provider,
            model: correction.model,
            api_key: correction.api_key,
        })
        .await
    }

    async fn propose(&self, request: AlternativeRequest) -> laravel::Result<serde_json::Value> {
        ask::<AlternativeText>(Ask {
            instructions: alternative_instructions(request.explanation_language),
            text: request.text,
            provider: request.provider,
            model: request.model,
            api_key: request.api_key,
        })
        .await
    }
}

/// One question for a provider's model.
struct Ask {
    instructions: String,
    text: String,
    provider: AiProvider,
    model: String,
    api_key: String,
}

/// Put the question to the provider the admin chose, within the request's time budget.
async fn ask<S: JsonSchema>(question: Ask) -> laravel::Result<serde_json::Value> {
    let Ask {
        instructions,
        text,
        provider,
        model,
        api_key,
    } = question;

    task::timeout(TIMEOUT_SECONDS.seconds(), async move {
        match provider {
            AiProvider::Anthropic => {
                let model = Anthropic::<DynamicModel>::builder()
                    .model_name(model)
                    .api_key(api_key)
                    .build()?;

                generate::<_, S>(model, &instructions, &text, Some("max_tokens")).await
            }
            AiProvider::OpenRouter => {
                let model = Openrouter::<DynamicModel>::builder()
                    .model_name(model)
                    .api_key(api_key)
                    .build()?;

                generate::<_, S>(model, &instructions, &text, Some("max_tokens")).await
            }
            AiProvider::OpenAi => {
                let model = OpenAI::<DynamicModel>::builder()
                    .model_name(model)
                    .api_key(api_key)
                    .build()?;

                generate::<_, S>(model, &instructions, &text, Some("max_completion_tokens")).await
            }
            AiProvider::Gemini => {
                let model = Google::<DynamicModel>::builder()
                    .model_name(model)
                    .api_key(api_key)
                    .build()?;

                generate::<_, S>(model, &instructions, &text, None).await
            }
        }
    })
    .await?
}

/// Ask one provider's model for its answer.
///
/// aisdk has no setter for the output token cap, so it is merged into the provider's
/// request body under the name that provider accepts. Gemini nests its own cap inside
/// `generationConfig`, which a top-level merge can't reach, so it keeps aisdk's default...
async fn generate<M, S>(
    model: M,
    instructions: &str,
    text: &str,
    token_cap: Option<&'static str>,
) -> laravel::Result<serde_json::Value>
where
    M: LanguageModel + StructuredOutputSupport + TextInputSupport,
    S: JsonSchema,
{
    let mut request = LanguageModelRequest::builder()
        .model(model)
        .system(instructions)
        .prompt(text)
        .schema::<S>()
        .max_retries(0u32)
        .body(match token_cap {
            Some(field) => json!({ field: MAX_OUTPUT_TOKENS }),
            None => json!({}),
        })
        .build();

    let answer = request.generate_text().await?;

    parse_answer(answer.text().unwrap_or_default())
}

/// Read the model's answer as JSON.
///
/// aisdk asks OpenAI, OpenRouter and Gemini for structured output, but passes no schema
/// to Anthropic, which answers in prose with the JSON inside. Take the outermost JSON
/// object, so a code fence or a sentence around it doesn't lose the answer...
pub fn parse_answer(answer: impl AsRef<str>) -> laravel::Result<serde_json::Value> {
    let answer = answer.as_ref();

    let json = match (answer.find('{'), answer.rfind('}')) {
        (Some(start), Some(end)) if start < end => &answer[start..=end],
        _ => answer,
    };

    Ok(serde_json::from_str(json)?)
}

/// The structure the model must answer with, as a schema every provider accepts.
///
/// It is written out rather than derived because OpenAI's strict mode takes only a
/// subset of JSON Schema: every object has to forbid extra properties and list every
/// property as required, and enums have to be `enum` rather than `oneOf` of constants.
struct CorrectedText;

impl JsonSchema for CorrectedText {
    fn schema_name() -> Cow<'static, str> {
        "CorrectedText".into()
    }

    fn schema_id() -> Cow<'static, str> {
        concat!(module_path!(), "::CorrectedText").into()
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        let segment_types: Vec<&str> = SegmentType::ALL.iter().map(|kind| kind.value()).collect();
        let categories: Vec<&str> = MistakeCategory::ALL.iter().map(|category| category.value()).collect();

        json_schema!({
            "type": "object",
            "additionalProperties": false,
            "required": ["segments", "mistakes", "vocabulary"],
            "properties": {
                "segments": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["text", "type", "original"],
                        "properties": {
                            "text": { "type": "string" },
                            "type": { "type": "string", "enum": segment_types },
                            "original": { "type": "string" },
                        },
                    },
                },
                "mistakes": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["original", "correction", "category", "explanation"],
                        "properties": {
                            "original": { "type": "string" },
                            "correction": { "type": "string" },
                            "category": { "type": "string", "enum": categories },
                            "explanation": { "type": "string" },
                        },
                    },
                },
                "vocabulary": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["phrase", "danish", "dictionary_form"],
                        "properties": {
                            "phrase": { "type": "string" },
                            "danish": { "type": "string" },
                            "dictionary_form": { "type": "string" },
                        },
                    },
                },
            },
        })
    }
}

/// The schema a correction must answer with, for tests and for debugging a provider.
pub fn correction_schema() -> Schema {
    CorrectedText::json_schema(&mut SchemaGenerator::default())
}

/// The schema an alternative must answer with.
pub fn alternative_schema() -> Schema {
    AlternativeText::json_schema(&mut SchemaGenerator::default())
}

/// The alternative's shape, written out for the same reason as the correction's.
struct AlternativeText;

impl JsonSchema for AlternativeText {
    fn schema_name() -> Cow<'static, str> {
        "AlternativeText".into()
    }

    fn schema_id() -> Cow<'static, str> {
        concat!(module_path!(), "::AlternativeText").into()
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "object",
            "additionalProperties": false,
            "required": ["alternative", "note"],
            "properties": {
                "alternative": { "type": "string" },
                "note": { "type": "string" },
            },
        })
    }
}

/// The instructions for rephrasing a corrected text.
///
/// Like the correction's, they spell the answer's shape out, because aisdk passes no
/// schema to Anthropic...
pub fn alternative_instructions(explanation: ExplanationLanguage) -> String {
    let explanation_language = explanation.label();

    format!(
        r#"You are a friendly Danish tutor. The learner has a text in Danish that is already correct, and wants to see another way to say the same thing.

Write one alternative version of the whole text in Danish.

- Keep the meaning exactly. Nothing may be added, dropped or changed in what the text says.
- Write it the way a Dane would say it naturally: other word choices, other sentence structure, other idioms.
- Keep the markdown formatting, line breaks and blank lines as they are, and keep the text about as long.
- Keep names, numbers, dates and quoted words as they are.
- If the text is already the most natural way to say it, make the smallest change you can rather than forcing a rewrite.

Then write "note": one short sentence in {explanation_language} saying what your version does differently, for example which word or construction you chose instead.

Answer with one JSON object and nothing else, with exactly the keys "alternative" and "note", matching this schema:
{schema}"#,
        schema = serde_json::to_string(&alternative_schema()).unwrap_or_default(),
    )
}

/// The instructions the agent should follow.
///
/// They spell the answer's shape out because Anthropic is asked for it in words rather
/// than through aisdk's structured output, which it leaves to the other providers...
pub fn instructions(helper: HelperLanguage, explanation: ExplanationLanguage) -> String {
    let helper_hint = if helper == HelperLanguage::Auto {
        "The braces can be in any language, most likely Spanish, English or Romanian. Detect the language of each one."
            .to_owned()
    } else {
        format!(
            "The braces are most likely in {}, but detect the language of each one anyway.",
            helper.label(),
        )
    };

    let categories = MistakeCategory::ALL
        .into_iter()
        .map(|category| format!("- {}: {}", category.value(), category.examples()))
        .collect::<Vec<_>>()
        .join("\n");

    let explanation_language = explanation.label();

    format!(
        r#"You are a friendly Danish tutor. A learner writes a text in Danish. Where they don't know the Danish words, they write them in another language inside curly braces, for example "Jeg kan lide din {{coche rojo}}". {helper_hint}

Correct the text and return it as structured data.

1. The corrected text. Replace every {{…}} phrase with natural Danish that fits the sentence, without the braces, and translate any other non-Danish words. Fix grammar, spelling, word order, inflection and clearly wrong punctuation. Make minimal corrections: keep the learner's own words, tone and meaning wherever they are correct, and never rewrite for style. Keep the markdown formatting, line breaks and blank lines exactly as written.

2. "segments": the corrected text split into consecutive pieces. Joining the "text" of every segment in order must reproduce the whole corrected text exactly, including spaces and newlines. Types:
- "unchanged": text kept exactly as the learner wrote it. "original" is "".
- "correction": text you changed because of a mistake. "original" is exactly what the learner wrote there, or "" for words you added. Use an empty "text" for words you removed.
- "translation": Danish that replaces a {{…}} phrase or a foreign word. "original" is the learner's phrase without braces.
Keep the changed segments as short as possible.

3. "mistakes": one entry per mistake in the learner's own Danish, with "original" (what they wrote), "correction", "category" and "explanation". Not knowing a word is not a mistake, so a {{…}} phrase alone never produces one, but a mistake around it, such as word order, does. Write each explanation in {explanation_language}, in one or two short sentences a learner understands, naming the rule. Use an empty list when there are no mistakes.

4. "vocabulary": one entry per {{…}} phrase or foreign word, with "phrase" (as the learner wrote it, without braces), "danish" (the Danish you used in the text) and "dictionary_form" (the Danish dictionary form: infinitive for verbs, singular indefinite for nouns, base form for adjectives; lowercase unless it is a proper noun).

Mistake categories:
{categories}

Example. The learner writes: I går jeg {{visite}} Aarhus
segments: [{{"text": "I går ", "type": "unchanged", "original": ""}}, {{"text": "besøgte jeg", "type": "correction", "original": "jeg {{visite}}"}}, {{"text": " Aarhus", "type": "unchanged", "original": ""}}]
mistakes: [{{"original": "I går jeg", "correction": "I går besøgte jeg", "category": "word_order", "explanation": "In a Danish main clause the verb comes second, so after \"I går\" the verb goes before the subject."}}]
vocabulary: [{{"phrase": "visite", "danish": "besøgte", "dictionary_form": "besøge"}}]

Answer with one JSON object and nothing else, with exactly the keys "segments", "mistakes" and "vocabulary", matching this schema:
{schema}"#,
        schema = serde_json::to_string(&correction_schema()).unwrap_or_default(),
    )
}
