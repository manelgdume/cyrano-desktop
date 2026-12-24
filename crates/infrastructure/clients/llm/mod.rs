//! Language models. Each provider has a folder with its client, which speaks its API and turns
//! every reply into an `LlmTurn`; beside it, the messages it sends (`_messages`), the reply
//! while it streams in (`_reply`) and the JSON it reads (`_wire`). What several of them use is
//! in `shared`, and `LlmClientFactory` creates the client of each provider.

mod anthropic;
mod gemini;
mod llm_client_factory;
mod ollama;
mod openai;
mod shared;

pub use llm_client_factory::LlmClientFactory;
pub(crate) use openai::OpenAiChatClient;
pub use shared::LlmClient;
