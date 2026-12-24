//! OpenAI's two APIs: Responses (OpenAI and xAI) and Chat Completions, which OpenRouter, DeepSeek
//! and local servers speak too.

mod input_modalities;
mod openai_chat_client;
mod openai_chat_messages;
mod openai_chat_reply;
mod openai_chat_wire;
mod openai_model;
mod openai_reasoning;
mod openai_responses_client;
mod openai_responses_messages;
mod openai_responses_reply;
mod openai_responses_wire;

pub(crate) use openai_chat_client::OpenAiChatClient;
pub(crate) use openai_responses_client::OpenAiResponsesClient;
