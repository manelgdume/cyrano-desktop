//! Models that run here with Ollama, through its own API.

mod ollama_client;
mod ollama_messages;
mod ollama_model;
mod ollama_reply;
mod ollama_wire;

pub(crate) use ollama_client::OllamaClient;
