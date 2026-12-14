use laravel::testing::prelude::*;
use serde_json::Value;

/// Walk every object in the schema, so a nested one can't quietly break the contract.
fn objects(schema: &Value) -> Vec<&Value> {
    let mut found = Vec::new();

    if schema.get("type") == Some(&Value::String("object".to_owned())) {
        found.push(schema);
    }

    match schema {
        Value::Object(fields) => found.extend(fields.values().flat_map(objects)),
        Value::Array(items) => found.extend(items.iter().flat_map(objects)),
        _ => {}
    }

    found
}

/// OpenAI's strict mode takes only a subset of JSON Schema, and rejects the whole
/// request when the schema steps outside it.
fn assert_strict(schema: &Value, expected_objects: usize) {
    let objects = objects(schema);

    assert!(objects.len() >= expected_objects, "{schema:#}");

    for object in objects {
        assert_eq!(
            object.get("additionalProperties"),
            Some(&Value::Bool(false)),
            "every object must forbid extra properties: {object:#}",
        );

        let properties = object["properties"]
            .as_object()
            .expect("an object lists its properties");
        let required = object["required"]
            .as_array()
            .expect("an object lists its required properties");

        assert_eq!(
            properties.len(),
            required.len(),
            "every property must be required: {object:#}",
        );
    }

    let serialized = schema.to_string();

    assert!(!serialized.contains("oneOf"), "{schema:#}");
    assert!(!serialized.contains("$ref"), "{schema:#}");
}

#[laravel::test]
async fn the_correction_schema_stays_inside_what_strict_structured_output_accepts(_app: Application) {
    let schema = serde_json::to_value(app::ai::correction_schema()).expect("a JSON schema");

    assert_strict(&schema, 4);

    let serialized = schema.to_string();

    assert!(serialized.contains(r#""enum":["unchanged","correction","translation"]"#));
    assert!(serialized.contains(r#""word_order""#));
}

#[laravel::test]
async fn the_alternative_schema_stays_inside_what_strict_structured_output_accepts(_app: Application) {
    let schema = serde_json::to_value(app::ai::alternative_schema()).expect("a JSON schema");

    assert_strict(&schema, 1);

    let serialized = schema.to_string();

    assert!(serialized.contains(r#""alternative""#));
    assert!(serialized.contains(r#""note""#));
}

#[laravel::test]
async fn the_answer_is_read_even_when_the_model_wraps_it(_app: Application) -> laravel::Result<()> {
    let answer = json!({"segments": [], "mistakes": [], "vocabulary": []});

    for wrapped in [
        answer.to_string(),
        format!("```json\n{answer}\n```"),
        format!("Here is the correction:\n\n{answer}\n\nLet me know if you need more."),
        format!("  {answer}  "),
    ] {
        assert_eq!(app::ai::parse_answer(&wrapped)?, answer, "{wrapped}");
    }

    assert!(app::ai::parse_answer("I can't help with that.").is_err());

    Ok(())
}

#[laravel::test]
async fn the_instructions_spell_out_the_answer_shape(_app: Application) {
    let instructions = app::ai::instructions(app::ai::HelperLanguage::Auto, app::models::ExplanationLanguage::English);

    assert!(instructions.contains("Answer with one JSON object and nothing else"));
    assert!(instructions.contains(r#""additionalProperties":false"#));
    assert!(instructions.contains("dictionary_form"));
}
