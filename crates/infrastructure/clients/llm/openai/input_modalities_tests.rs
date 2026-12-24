use super::*;
use serde_json::json;

#[test]
fn follows_openrouter_input_modalities() {
    let entry = json!({ "architecture": { "input_modalities": ["text", "image", "file"] } });

    let inputs = InputModalities::of(&entry).unwrap();

    assert!(inputs.images && inputs.pdfs && !inputs.videos);
}

#[test]
fn a_model_that_does_not_list_its_inputs_has_none() {
    assert_eq!(InputModalities::of(&json!({ "id": "m" })), None);
}
