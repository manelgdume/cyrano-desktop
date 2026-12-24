//! The models of a local server.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_local_model_is_listed_with_its_context_window() {
    let setup = Setup::new();

    let listed = setup.call("list_models_command", json!({ "all": true, "refresh": true }));

    let models = Setup::items(&listed["models"]);
    let model = models
        .iter()
        .find(|model| model["key"] == Setup::model())
        .unwrap_or_else(|| panic!("{} is not in {listed}", Setup::model()));
    assert_eq!(model["local"], true);
    assert!(model["contextWindow"].as_u64().unwrap() > 0, "{model}");
}
