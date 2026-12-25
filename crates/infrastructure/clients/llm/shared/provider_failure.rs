use cyrano_domain::exceptions::ProviderError;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::StatusCode;
use std::time::Duration;

/// Tells what a provider's failure is by what it says: one that waiting may solve, a conversation
/// that is too long, or any other.
pub(crate) struct ProviderFailure;

impl ProviderFailure {
    /// How the providers and local servers say that the conversation does not fit.
    const TOO_LONG: [&str; 9] = [
        "context_length_exceeded",
        "maximum context length",
        "context window",
        "context length",
        "context size",
        "prompt is too long",
        "input is too long",
        "input token count",
        "too many input tokens",
    ];

    /// A reply with an error status. `reason` has what the provider said.
    pub(crate) fn of_status(status: StatusCode, headers: &HeaderMap, reason: String) -> ProviderError {
        let is_too_long = match status {
            StatusCode::PAYLOAD_TOO_LARGE => true,
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => Self::is_too_long(&reason),
            _ => false,
        };
        if is_too_long {
            return ProviderError::ContextExceeded(reason);
        }
        let waiting_helps = match status {
            StatusCode::TOO_MANY_REQUESTS => !Self::is_out_of_credit(&reason),
            StatusCode::REQUEST_TIMEOUT => true,
            status => status.is_server_error() && status != StatusCode::NOT_IMPLEMENTED,
        };
        if !waiting_helps {
            return ProviderError::RequestFailed(reason);
        }
        let retry_after = headers
            .get(RETRY_AFTER)
            .and_then(|value| value.to_str().ok()?.trim().parse().ok())
            .map(Duration::from_secs);
        ProviderError::Temporary { reason, retry_after }
    }

    /// A request that did not arrive, or a reply that broke off.
    pub(crate) fn of_broken_reply(reason: String) -> ProviderError {
        if Self::is_too_long(&reason) {
            return ProviderError::ContextExceeded(reason);
        }
        ProviderError::Temporary {
            reason,
            retry_after: None,
        }
    }

    fn is_too_long(reason: &str) -> bool {
        let reason = reason.to_ascii_lowercase();
        Self::TOO_LONG.iter().any(|said| reason.contains(said))
    }

    /// OpenAI answers the same status to who has no credit left and to who goes too fast. Gemini
    /// says the same of both, but names a time when waiting is enough.
    fn is_out_of_credit(reason: &str) -> bool {
        let reason = reason.to_ascii_lowercase();
        reason.contains("billing") && !reason.contains("retry in")
    }
}

#[cfg(test)]
#[path = "provider_failure_tests.rs"]
mod tests;
