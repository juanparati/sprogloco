use app::ai::{MistakeCategory, SegmentType, Translation};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn translation(segments: Value) -> Translation {
    Translation::from_answer(json!({
        "segments": segments,
        "mistakes": [],
        "vocabulary": [],
    }))
    .expect("the answer is well formed")
}

#[laravel::test]
async fn it_highlights_corrections_with_what_the_learner_wrote(_app: Application) {
    let translation = translation(json!([
        {"text": "I går ", "type": "unchanged", "original": ""},
        {"text": "besøgte jeg", "type": "correction", "original": "jeg {visite}"},
        {"text": " Aarhus", "type": "unchanged", "original": ""},
    ]));

    assert_eq!(
        translation.html(),
        "<p>I går <mark class=\"change change-correction\" title=\"You wrote: jeg {visite}\">besøgte jeg</mark> Aarhus</p>\n",
    );
}

#[laravel::test]
async fn it_highlights_translations_with_the_braced_phrase(_app: Application) {
    let translation = translation(json!([
        {"text": "Jeg kan lide din ", "type": "unchanged", "original": ""},
        {"text": "røde bil", "type": "translation", "original": "coche rojo"},
    ]));

    assert_eq!(
        translation.html(),
        "<p>Jeg kan lide din <mark class=\"change change-translation\" title=\"{coche rojo}\">røde bil</mark></p>\n",
    );
}

#[laravel::test]
async fn it_escapes_what_the_learner_wrote_in_the_hover_title(_app: Application) {
    let translation = translation(json!([
        {"text": "Hej", "type": "correction", "original": "\"><script>alert(1)</script>"},
    ]));

    let html = translation.html();

    assert!(html.contains("title=\"You wrote: &quot;&gt;&lt;script&gt;"), "{html}");
    assert!(!html.contains("<script>"), "{html}");
}

#[laravel::test]
async fn it_strips_raw_html_from_the_text(_app: Application) {
    let translation = translation(json!([
        {"text": "Hej <script>alert(1)</script> ven", "type": "unchanged", "original": ""},
    ]));

    assert!(!translation.html().contains("<script>"));
}

#[laravel::test]
async fn it_keeps_list_markers_outside_highlights(_app: Application) {
    let translation = translation(json!([
        {"text": "- Jeg har en hund\n", "type": "unchanged", "original": ""},
        {"text": "- Jeg har et hus", "type": "correction", "original": "- Jeg har en hus"},
    ]));

    assert!(
        translation.html().contains(
            "<li><mark class=\"change change-correction\" title=\"You wrote: - Jeg har en hus\">Jeg har et hus</mark></li>"
        ),
        "{}",
        translation.html(),
    );
}

#[laravel::test]
async fn it_highlights_each_paragraph_of_a_multi_paragraph_change_separately(_app: Application) {
    let translation = translation(json!([
        {"text": "Hej Bo\n\nMed venlig hilsen", "type": "correction", "original": "Hej Bo, med venlig hilsen"},
    ]));

    let html = translation.html();

    assert!(html.contains("<p><mark class=\"change change-correction\" title=\"You wrote: Hej Bo, med venlig hilsen\">Hej Bo</mark></p>"), "{html}");
    assert!(html.contains("<p><mark class=\"change change-correction\" title=\"You wrote: Hej Bo, med venlig hilsen\">Med venlig hilsen</mark></p>"), "{html}");
}

#[laravel::test]
async fn it_highlights_a_change_inside_link_text(_app: Application) {
    let translation = translation(json!([
        {"text": "[Se ", "type": "unchanged", "original": ""},
        {"text": "huset", "type": "correction", "original": "hus"},
        {"text": "](https://example.com)", "type": "unchanged", "original": ""},
    ]));

    assert_eq!(
        translation.html(),
        "<p><a href=\"https://example.com\">Se <mark class=\"change change-correction\" title=\"You wrote: hus\">huset</mark></a></p>\n",
    );
}

#[laravel::test]
async fn it_renders_without_highlights_when_a_change_sits_inside_a_link_url(_app: Application) {
    let translation = translation(json!([
        {"text": "[Se huset](https://example.com/", "type": "unchanged", "original": ""},
        {"text": "hus", "type": "correction", "original": "huis"},
        {"text": ")", "type": "unchanged", "original": ""},
    ]));

    assert_eq!(
        translation.html(),
        "<p><a href=\"https://example.com/hus\">Se huset</a></p>\n",
    );
}

#[laravel::test]
async fn it_removes_highlight_markers_the_ai_put_in_its_answer(_app: Application) {
    let translation = translation(json!([
        {"text": "Hej \u{E000}0\u{E001}ven\u{E002}", "type": "unchanged", "original": ""},
    ]));

    assert_eq!(translation.html(), "<p>Hej 0ven</p>\n");
}

#[laravel::test]
async fn the_excerpt_is_plain_text_shortened_to_the_limit(_app: Application) {
    let translation = translation(json!([
        {"text": "# Kære Bo\n\nTak for **dejlig** mad & vin i går aftes.", "type": "unchanged", "original": ""},
    ]));

    assert_eq!(translation.excerpt(25), "Kære Bo Tak for dejlig...");
}

#[laravel::test]
async fn unknown_categories_and_segment_types_are_tolerated(_app: Application) {
    let translation = Translation::from_answer(json!({
        "segments": [{"text": "Hej", "type": "rewrite", "original": "Hey"}],
        "mistakes": [{"original": "Hey", "correction": "Hej", "category": "greetings", "explanation": "Danish spelling."}],
        "vocabulary": [],
    }))
    .expect("unknown enum values fall back");

    assert_eq!(translation.segments[0].r#type, SegmentType::Correction);
    assert_eq!(translation.mistakes[0].category, MistakeCategory::Other);
}

#[laravel::test]
async fn it_rejects_an_answer_without_segments(_app: Application) {
    assert!(Translation::from_answer(json!({"segments": [], "mistakes": [], "vocabulary": []})).is_err());
}

#[laravel::test]
async fn it_rejects_an_answer_with_an_empty_text(_app: Application) {
    assert!(
        Translation::from_answer(json!({
            "segments": [{"text": "  \n", "type": "unchanged", "original": ""}],
            "mistakes": [],
            "vocabulary": [],
        }))
        .is_err()
    );
}

#[laravel::test]
async fn it_rejects_a_malformed_answer(_app: Application) {
    assert!(Translation::from_answer(json!({"segments": "not a list"})).is_err());
}

#[laravel::test]
async fn it_round_trips_through_the_stored_shape(_app: Application) -> laravel::Result<()> {
    let translation = Translation::from_answer(json!({
        "segments": [{"text": "Hej", "type": "correction", "original": "Hey"}],
        "mistakes": [{"original": "Hey", "correction": "Hej", "category": "spelling", "explanation": "Danish spelling."}],
        "vocabulary": [{"phrase": "hello", "danish": "hej", "dictionary_form": "hej"}],
    }))
    .expect("the answer is well formed");

    let stored = serde_json::to_value(&translation)?;

    assert_eq!(Translation::from_answer(stored).unwrap(), translation);

    Ok(())
}
