use ammonia::Builder;
use comrak::Options;
use comrak::nodes::NodeValue;
use laravel::db;
use laravel::prelude::*;
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::ai::TranslationFailed;

/// Private-use characters that mark highlights while the markdown is rendered. They are
/// stripped from the AI's answer, so they can't come from the text itself.
const HIGHLIGHT_START: char = '\u{E000}';
const HIGHLIGHT_BODY: char = '\u{E001}';
const HIGHLIGHT_END: char = '\u{E002}';

/// How the markers start once percent-encoded, which happens when a highlight lands inside a link URL.
const ENCODED_MARKER_PREFIX: &str = "%EE%80%8";

/// Leading indentation and list, heading or quote markers must stay outside a highlight,
/// or the markdown block they start would no longer be recognized.
static BLOCK_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*(?:(?:[-*+]|\d{1,9}[.)]|#{1,6}|>)\s+)?)").unwrap());

static OPENING_MARKER: LazyLock<Regex> = LazyLock::new(|| Regex::new("\u{E000}(\\d+)\u{E001}").unwrap());

static MARKER_IN_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new("<[^>]*[\u{E000}\u{E001}\u{E002}][^>]*>").unwrap());

/// A corrected text as the AI returned it, ready to store and to render.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json, schemars::JsonSchema)]
pub struct Translation {
    pub segments: Vec<Segment>,
    pub mistakes: Vec<Mistake>,
    pub vocabulary: Vec<Lookup>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Segment {
    pub text: String,
    pub r#type: SegmentType,
    pub original: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Mistake {
    pub original: String,
    pub correction: String,
    pub category: MistakeCategory,
    pub explanation: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Lookup {
    pub phrase: String,
    pub danish: String,
    pub dictionary_form: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SegmentType {
    /// Text kept exactly as the user wrote it.
    Unchanged,
    /// Text changed because the user made a mistake.
    Correction,
    /// Danish that replaces a {braced} phrase or a foreign word.
    Translation,
}

impl Translation {
    /// Build a translation from the AI's structured answer or from a stored result.
    ///
    /// Unknown categories and segment types are tolerated, since some providers don't
    /// enforce the schema's enums, but a missing field or an empty text is rejected.
    pub fn from_answer(answer: serde_json::Value) -> Result<Self, TranslationFailed> {
        let answer: Answer = deserialize_answer(answer)?;

        let translation = Self {
            segments: answer
                .segments
                .into_iter()
                .map(|segment| Segment {
                    text: clean(&segment.text),
                    r#type: SegmentType::parse(&segment.r#type),
                    original: clean(&segment.original),
                })
                .collect(),
            mistakes: answer
                .mistakes
                .into_iter()
                .map(|mistake| Mistake {
                    original: clean(&mistake.original),
                    correction: clean(&mistake.correction),
                    category: MistakeCategory::parse(&mistake.category),
                    explanation: clean(&mistake.explanation),
                })
                .collect(),
            vocabulary: answer
                .vocabulary
                .into_iter()
                .map(|lookup| Lookup {
                    phrase: clean(&lookup.phrase),
                    danish: clean(&lookup.danish),
                    dictionary_form: clean(&lookup.dictionary_form),
                })
                .collect(),
        };

        if translation.segments.is_empty() {
            tracing::warn!("The translation had no segments.");

            return Err(TranslationFailed);
        }

        if translation.corrected_text().trim().is_empty() {
            tracing::warn!("The translation had an empty text.");

            return Err(TranslationFailed);
        }

        Ok(translation)
    }

    /// Get the corrected text as markdown.
    pub fn corrected_text(&self) -> String {
        self.segments.iter().map(|segment| segment.text.as_str()).collect()
    }

    /// Get the corrected text as plain text, shortened for use as a title.
    pub fn excerpt(&self, limit: usize) -> String {
        limit_words(&squish(&plain_text(&self.corrected_text())), limit)
    }

    /// The translation in the shape the result panel displays.
    pub fn to_presentation(&self) -> PresentedTranslation {
        PresentedTranslation {
            html: self.html(),
            text: self.corrected_text(),
            mistakes: self
                .mistakes
                .iter()
                .map(|mistake| PresentedMistake {
                    original: mistake.original.clone(),
                    correction: mistake.correction.clone(),
                    category: mistake.category.value(),
                    category_label: mistake.category.label(),
                    explanation: mistake.explanation.clone(),
                })
                .collect(),
            vocabulary: self.vocabulary.clone(),
        }
    }

    /// Render the corrected text to HTML, wrapping every change in a `<mark>`.
    ///
    /// Raw HTML in the text is stripped. If a highlight can't be placed cleanly, for
    /// example inside a link, the text is rendered without highlights instead.
    pub fn html(&self) -> String {
        let mut markdown = String::new();

        for (index, segment) in self.segments.iter().enumerate() {
            if segment.r#type == SegmentType::Unchanged {
                markdown.push_str(&segment.text);
            } else {
                let at_line_start = markdown.is_empty() || markdown.ends_with('\n');

                markdown.push_str(&highlight(&segment.text, index, at_line_start));
            }
        }

        let html = render_markdown(&markdown);

        if MARKER_IN_TAG.is_match(&html) || html.contains(ENCODED_MARKER_PREFIX) {
            return render_markdown(&self.corrected_text());
        }

        let html = OPENING_MARKER.replace_all(&html, |captures: &Captures| {
            let index: usize = captures[1].parse().expect("the marker holds a segment index");

            opening_tag(&self.segments[index])
        });

        let html = html.replace(HIGHLIGHT_END, "</mark>");

        if html.matches("<mark ").count() != html.matches("</mark>").count() {
            return render_markdown(&self.corrected_text());
        }

        html
    }
}

/// The translation in the shape the result panel displays.
#[derive(Debug, Serialize)]
pub struct PresentedTranslation {
    pub html: String,
    pub text: String,
    pub mistakes: Vec<PresentedMistake>,
    pub vocabulary: Vec<Lookup>,
}

#[derive(Debug, Serialize)]
pub struct PresentedMistake {
    pub original: String,
    pub correction: String,
    pub category: &'static str,
    pub category_label: &'static str,
    pub explanation: String,
}

/// Turn markdown into plain text, keeping paragraph and line breaks.
pub fn plain_text(markdown: &str) -> String {
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, markdown, &render_options());
    let mut text = String::new();

    for node in root.descendants() {
        match &node.data.borrow().value {
            NodeValue::Text(literal) => text.push_str(literal),
            NodeValue::Code(code) => text.push_str(&code.literal),
            NodeValue::SoftBreak | NodeValue::LineBreak => text.push('\n'),
            value if value.block() && !text.is_empty() && !text.ends_with('\n') => {
                text.push('\n');
            }
            _ => {}
        }
    }

    text.trim().to_owned()
}

/// Wrap each line of a changed segment in highlight markers.
fn highlight(text: &str, index: usize, at_line_start: bool) -> String {
    text.split('\n')
        .enumerate()
        .map(|(line_number, line)| {
            let prefix = if at_line_start || line_number > 0 {
                BLOCK_PREFIX
                    .captures(line)
                    .map_or("", |captures| captures.get(1).map_or("", |prefix| prefix.as_str()))
            } else {
                ""
            };

            let line = &line[prefix.len()..];

            if line.is_empty() {
                prefix.to_owned()
            } else {
                format!("{prefix}{HIGHLIGHT_START}{index}{HIGHLIGHT_BODY}{line}{HIGHLIGHT_END}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Build the opening `<mark>` tag for a changed segment.
fn opening_tag(segment: &Segment) -> String {
    let title = match segment.r#type {
        SegmentType::Translation => format!("{{{}}}", segment.original),
        _ if segment.original.is_empty() => "Added".to_owned(),
        _ => format!("You wrote: {}", segment.original),
    };

    format!(
        r#"<mark class="change change-{}" title="{}">"#,
        segment.r#type.value(),
        escape(&title),
    )
}

/// Render markdown with raw HTML and unsafe links removed.
fn render_markdown(markdown: &str) -> String {
    let html = comrak::markdown_to_html(markdown, &render_options());

    Builder::default().link_rel(None).clean(&html).to_string()
}

fn render_options() -> Options<'static> {
    Options::default()
}

/// Remove the highlight markers from text the AI returned.
fn clean(value: &str) -> String {
    value.replace([HIGHLIGHT_START, HIGHLIGHT_BODY, HIGHLIGHT_END], "")
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Collapse every run of whitespace into a single space.
fn squish(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Shorten to the limit without cutting a word in half.
fn limit_words(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }

    let cut: String = value.chars().take(limit).collect();
    let kept = cut.rsplit_once(' ').map_or(cut.as_str(), |(start, _)| start);

    format!("{}...", kept.trim_end())
}

impl SegmentType {
    pub const ALL: [Self; 3] = [Self::Unchanged, Self::Correction, Self::Translation];

    fn parse(value: &str) -> Self {
        match value {
            "unchanged" => Self::Unchanged,
            "translation" => Self::Translation,
            _ => Self::Correction,
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            Self::Unchanged => "unchanged",
            Self::Correction => "correction",
            Self::Translation => "translation",
        }
    }
}

/// The categories the model must choose from, one per mistake.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize, Enum, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MistakeCategory {
    WordOrder,
    NounGender,
    Definiteness,
    PluralForms,
    AdjectiveEndings,
    VerbTense,
    VerbForms,
    Pronouns,
    Prepositions,
    WordChoice,
    Spelling,
    Punctuation,
    Other,
}

impl MistakeCategory {
    pub const ALL: [Self; 13] = [
        Self::WordOrder,
        Self::NounGender,
        Self::Definiteness,
        Self::PluralForms,
        Self::AdjectiveEndings,
        Self::VerbTense,
        Self::VerbForms,
        Self::Pronouns,
        Self::Prepositions,
        Self::WordChoice,
        Self::Spelling,
        Self::Punctuation,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WordOrder => "Word order",
            Self::NounGender => "Noun gender (en/et)",
            Self::Definiteness => "Definite/indefinite form",
            Self::PluralForms => "Plural forms",
            Self::AdjectiveEndings => "Adjective endings",
            Self::VerbTense => "Verb tense",
            Self::VerbForms => "Verb forms",
            Self::Pronouns => "Pronouns",
            Self::Prepositions => "Prepositions",
            Self::WordChoice => "Word choice",
            Self::Spelling => "Spelling",
            Self::Punctuation => "Punctuation & capitalization",
            Self::Other => "Other",
        }
    }

    /// The examples that tell the model what belongs in the category.
    pub fn examples(self) -> &'static str {
        match self {
            Self::WordOrder => {
                "verb-second rule, inversion, placement of \"ikke\" and other adverbs, word order in subordinate clauses"
            }
            Self::NounGender => "en/et",
            Self::Definiteness => "bilen / en bil / den røde bil",
            Self::PluralForms => "biler, huse, børn",
            Self::AdjectiveEndings => "rød / rødt / røde",
            Self::VerbTense => "present, past, perfect, future",
            Self::VerbForms => "infinitive, \"at\", participles, passive with -s",
            Self::Pronouns => "han/ham, sin/hans, der/som",
            Self::Prepositions => "i/på/til/ved",
            Self::WordChoice => "ved/kender, lille/små",
            Self::Spelling => "misspelled words, æ/ø/å",
            Self::Punctuation => "only clear errors; optional commas such as \"startkomma\" are not mistakes",
            Self::Other => "anything that fits no other category",
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            Self::WordOrder => "word_order",
            Self::NounGender => "noun_gender",
            Self::Definiteness => "definiteness",
            Self::PluralForms => "plural_forms",
            Self::AdjectiveEndings => "adjective_endings",
            Self::VerbTense => "verb_tense",
            Self::VerbForms => "verb_forms",
            Self::Pronouns => "pronouns",
            Self::Prepositions => "prepositions",
            Self::WordChoice => "word_choice",
            Self::Spelling => "spelling",
            Self::Punctuation => "punctuation",
            Self::Other => "other",
        }
    }

    fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|category| category.value() == value)
            .unwrap_or(Self::Other)
    }
}

/// The answer's shape before its enums are parsed, so an unknown value doesn't fail decoding.
#[derive(Deserialize)]
struct Answer {
    segments: Vec<AnswerSegment>,
    mistakes: Vec<AnswerMistake>,
    vocabulary: Vec<Lookup>,
}

#[derive(Deserialize)]
struct AnswerSegment {
    text: String,
    r#type: String,
    original: String,
}

#[derive(Deserialize)]
struct AnswerMistake {
    original: String,
    correction: String,
    category: String,
    explanation: String,
}

/// Decode the answer, logging which field was wrong but never the text itself.
fn deserialize_answer(answer: serde_json::Value) -> Result<Answer, TranslationFailed> {
    serde_path_to_error::deserialize(answer).map_err(|error| {
        tracing::warn!(field = %error.path(), "The translation had an unexpected structure.");

        TranslationFailed
    })
}
