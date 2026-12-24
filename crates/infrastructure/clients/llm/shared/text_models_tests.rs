use super::*;
use serde_json::json;

fn named(id: &str) -> bool {
    TextModels::includes(id, &json!({ "id": id }))
}

#[test]
fn keeps_chat_models_by_name() {
    for id in [
        "gpt-6-luna",
        "gpt-4.1-mini",
        "o3",
        "gpt-5-codex",
        "grok-4",
        "deepseek-chat",
        "gemini-2.5-pro",
        "qwen2.5-coder-7b-instruct",
        "llama3.1:8b",
    ] {
        assert!(named(id), "{id}");
    }
}

#[test]
fn drops_models_that_are_not_text_by_name() {
    for id in [
        "text-embedding-3-large",
        "nomic-embed-text:latest",
        "whisper-1",
        "gpt-4o-transcribe",
        "gpt-4o-mini-tts",
        "gpt-audio",
        "gpt-realtime",
        "gpt-image-1",
        "dall-e-3",
        "sora-2",
        "omni-moderation-latest",
        "gpt-4o-search-preview",
        "computer-use-preview",
        "gpt-3.5-turbo-instruct",
        "davinci-002",
        "grok-imagine-video",
        "gemini-2.5-flash-image",
        "gemini-2.5-flash-preview-tts",
        "gemini-live-2.5-flash",
        "gemini-embedding-001",
        "veo-3.0-generate-001",
        "imagen-4.0-generate-001",
        "o3-deep-research",
    ] {
        assert!(!named(id), "{id}");
    }
}

#[test]
fn follows_openrouter_modalities() {
    for (id, architecture, expected) in [
        (
            "anthropic/claude-opus-5-5",
            json!({ "output_modalities": ["text"] }),
            true,
        ),
        (
            "openai/gpt-6-luna-image",
            json!({ "output_modalities": ["image", "text"] }),
            false,
        ),
        ("vendor/painter", json!({ "output_modalities": ["image"] }), false),
        (
            "vendor/vision-chat",
            json!({ "modality": "text+image->text" }),
            true,
        ),
        ("vendor/painter", json!({ "modality": "text->image" }), false),
    ] {
        let entry = json!({ "architecture": architecture });
        assert_eq!(TextModels::includes(id, &entry), expected, "{id}: {entry}");
    }
}

#[test]
fn follows_a_type_field() {
    for (kind, expected) in [
        ("chat", true),
        ("llm", true),
        ("embeddings", false),
        ("image", false),
    ] {
        assert_eq!(
            TextModels::includes("m", &json!({ "type": kind })),
            expected,
            "{kind}"
        );
    }
}
