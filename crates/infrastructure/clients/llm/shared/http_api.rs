//! The HTTP side every REST provider client shares: base URL, authentication, timeouts,
//! readable errors and the server-sent-events stream. Clients only translate their format.

use super::provider_failure::ProviderFailure;
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_shared::sse;
use serde_json::Value;
use std::time::Duration;

/// How requests prove who is calling.
pub(crate) enum Auth {
    None,
    Bearer(String),
    /// A named header, such as Gemini's `x-goog-api-key`.
    Header(&'static str, String),
}

pub(crate) struct HttpApi {
    label: String,
    base_url: String,
    auth: Auth,
    headers: Vec<(&'static str, &'static str)>,
    http: reqwest::Client,
}

impl HttpApi {
    pub(crate) fn new(label: &str, base_url: &str, auth: Auth) -> ProviderResult<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| ProviderError::request_failed(format!("{label}: {e}")))?;
        Ok(Self {
            label: label.into(),
            base_url: base_url.trim_end_matches('/').into(),
            auth,
            headers: Vec::new(),
            http,
        })
    }

    /// Sends `name: value` on every request.
    pub(crate) fn with_header(mut self, name: &'static str, value: &'static str) -> Self {
        self.headers.push((name, value));
        self
    }

    /// An error that names the provider.
    pub(crate) fn failure(&self, reason: impl std::fmt::Display) -> ProviderError {
        ProviderError::request_failed(format!("{}: {reason}", self.label))
    }

    /// A request that did not arrive, or a reply that broke off: asking again may work.
    pub(crate) fn broken_reply(&self, reason: impl std::fmt::Display) -> ProviderError {
        ProviderFailure::of_broken_reply(format!("{}: {reason}", self.label))
    }

    /// Fails when a streamed event reports an `error`.
    pub(crate) fn check_event(&self, event: &Value) -> ProviderResult<()> {
        // Some servers send the field on every event, null when all is well.
        match event.get("error").filter(|error| !error.is_null()) {
            Some(error) => {
                let reason = error["message"].as_str().or_else(|| error.as_str());
                Err(self.broken_reply(reason.unwrap_or("stream error")))
            }
            None => Ok(()),
        }
    }

    fn request(&self, method: reqwest::Method, url: impl reqwest::IntoUrl) -> reqwest::RequestBuilder {
        let mut request = self.http.request(method, url);
        request = match &self.auth {
            Auth::None => request,
            Auth::Bearer(key) => request.bearer_auth(key),
            Auth::Header(name, key) => request.header(*name, key),
        };
        for (name, value) in &self.headers {
            request = request.header(*name, *value);
        }
        request
    }

    /// `GET path` as JSON.
    pub(crate) async fn get_json(
        &self,
        path: &str,
        query: &[(&str, &str)],
        timeout: Duration,
    ) -> ProviderResult<Value> {
        let mut url =
            reqwest::Url::parse(&format!("{}{path}", self.base_url)).map_err(|e| self.failure(e))?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        let response = self
            .request(reqwest::Method::GET, url)
            .timeout(timeout)
            .send()
            .await
            .map_err(|e| self.failure(e))?;
        sse::check(response, &self.label)
            .await
            .map_err(ProviderError::request_failed)?
            .json()
            .await
            .map_err(|e| self.failure(e))
    }

    /// `POST path` with a JSON body, for a JSON reply.
    pub(crate) async fn post_json(&self, path: &str, body: &Value) -> ProviderResult<Value> {
        let response = self
            .request(reqwest::Method::POST, format!("{}{path}", self.base_url))
            .timeout(Duration::from_secs(10))
            .json(body)
            .send()
            .await
            .map_err(|e| self.failure(e))?;
        sse::check(response, &self.label)
            .await
            .map_err(ProviderError::request_failed)?
            .json()
            .await
            .map_err(|e| self.failure(e))
    }

    /// `POST path` with a JSON body, for a streamed reply. The error has the readable
    /// message, so callers can retry a smaller request after a 400.
    pub(crate) async fn post_stream(&self, path: &str, body: &Value) -> ProviderResult<reqwest::Response> {
        let response = self
            .request(reqwest::Method::POST, format!("{}{path}", self.base_url))
            .json(body)
            .send()
            .await
            .map_err(|e| self.broken_reply(e))?;
        let (status, headers) = (response.status(), response.headers().clone());
        sse::check(response, &self.label)
            .await
            .map_err(|reason| ProviderFailure::of_status(status, &headers, reason))
    }

    /// Calls `on_event` with each streamed JSON event.
    pub(crate) async fn for_each_event(
        &self,
        response: reqwest::Response,
        mut on_event: impl FnMut(Value) -> ProviderResult<()>,
    ) -> ProviderResult<()> {
        sse::for_each_data(response, &self.label, ProviderFailure::of_broken_reply, |data| {
            on_event(serde_json::from_str(data).map_err(|e| self.failure(e))?)
        })
        .await
    }

    /// Calls `on_line` with each JSON object of a newline-delimited stream (Ollama's).
    pub(crate) async fn for_each_line(
        &self,
        response: reqwest::Response,
        mut on_line: impl FnMut(Value) -> ProviderResult<()>,
    ) -> ProviderResult<()> {
        use futures::StreamExt;
        let mut stream = response.bytes_stream();
        let mut buffer: Vec<u8> = Vec::new();
        let mut handle = |line: &[u8]| -> ProviderResult<()> {
            let line = String::from_utf8_lossy(line);
            let line = line.trim();
            if line.is_empty() {
                return Ok(());
            }
            on_line(serde_json::from_str(line).map_err(|e| self.failure(e))?)
        };
        while let Some(chunk) = stream.next().await {
            buffer.extend_from_slice(&chunk.map_err(|e| self.broken_reply(e))?);
            while let Some(line_end) = buffer.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = buffer.drain(..=line_end).collect();
                handle(&line)?;
            }
        }
        handle(&buffer)
    }
}

#[cfg(test)]
#[path = "http_api_tests.rs"]
mod tests;
