//! Minimal server-sent-events reader over a reqwest response.

use futures::StreamExt;

/// Calls `on_data` with each `data:` payload, until the stream ends or `[DONE]`. A broken
/// stream becomes an error through `failed`.
pub async fn for_each_data<E>(
    response: reqwest::Response,
    label: &str,
    failed: impl Fn(String) -> E,
    mut on_data: impl FnMut(&str) -> Result<(), E>,
) -> Result<(), E> {
    let mut stream = response.bytes_stream();
    let mut buffer: Vec<u8> = Vec::new();
    let mut data = String::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| failed(format!("{label}: {e}")))?;
        buffer.extend_from_slice(&chunk);
        while let Some(line_end) = buffer.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buffer.drain(..=line_end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\n', '\r']);
            if line.is_empty() {
                if !data.is_empty() {
                    if data == "[DONE]" {
                        return Ok(());
                    }
                    on_data(&data)?;
                    data.clear();
                }
            } else if let Some(text) = line.strip_prefix("data:") {
                if !data.is_empty() {
                    data.push('\n');
                }
                data.push_str(text.trim_start());
            }
        }
    }
    if !data.is_empty() && data != "[DONE]" {
        on_data(&data)?;
    }
    Ok(())
}

/// Turns a non-2xx response into a readable error message.
pub async fn check(response: reqwest::Response, label: &str) -> Result<reqwest::Response, String> {
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let detail = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|error| {
            error["error"]["message"]
                .as_str()
                .or_else(|| error["error"].as_str())
                .or_else(|| error["message"].as_str())
                .map(String::from)
        })
        .unwrap_or_else(|| body.chars().take(300).collect());
    Err(format!("{label}: HTTP {status}: {detail}"))
}
