use std::io::Read;

/// What a shell prints, as text.
#[derive(Default)]
pub(super) struct PtyOutput {
    /// Bytes read but not given yet.
    pending: Vec<u8>,
}

impl PtyOutput {
    /// Calls `on_text` with the output as it comes, until the shell closes it.
    pub(super) fn stream(mut reader: impl Read, on_text: impl Fn(String)) {
        let mut chunk = [0u8; 8192];
        let mut output = Self::default();
        while let Ok(read @ 1..) = reader.read(&mut chunk) {
            let text = output.take_text(&chunk[..read]);
            if !text.is_empty() {
                on_text(text);
            }
        }
    }

    /// The text so far, but for a character that has not come whole.
    fn take_text(&mut self, chunk: &[u8]) -> String {
        self.pending.extend_from_slice(chunk);
        let valid = match std::str::from_utf8(&self.pending) {
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            // Bytes that make no sense are replaced below.
            _ => self.pending.len(),
        };
        let rest = self.pending.split_off(valid);
        let text = String::from_utf8_lossy(&self.pending).into_owned();
        self.pending = rest;
        text
    }
}

#[cfg(test)]
#[path = "pty_output_tests.rs"]
mod tests;
