use super::*;

#[test]
fn deepseek_names_the_efforts_its_own_way() {
    let deepseek = OpenAiChatClient::new(
        "deepseek",
        "DeepSeek",
        ModelFamily::DeepSeek,
        "https://api.deepseek.com",
        None,
    )
    .unwrap();

    assert_eq!(deepseek.effort_value(Effort::Off), "none");
    assert_eq!(deepseek.effort_value(Effort::Max), "max");
}

#[test]
fn only_deepseek_models_get_a_name_of_their_own() {
    let name = |family, entry: Value| {
        let client = OpenAiChatClient::new("id", "Label", family, "https://example.com", None).unwrap();
        client.model_info(&entry).unwrap().label
    };

    let deepseek = json!({"id": "deepseek-v4-pro"});
    assert_eq!(name(ModelFamily::DeepSeek, deepseek.clone()), "DeepSeek V4 Pro");
    assert_eq!(name(ModelFamily::Routed, deepseek), "deepseek-v4-pro");
    let named = json!({"id": "deepseek/deepseek-v4", "name": "DeepSeek: V4"});
    assert_eq!(name(ModelFamily::Routed, named), "DeepSeek: V4");
}
