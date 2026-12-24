//! Passwords and tokens in the addresses of repositories.

pub(crate) struct UrlCredentials;

impl UrlCredentials {
    /// Hides the password or token of every URL in `text` (`https://token@host`). The user name of
    /// other addresses (`ssh://git@host`) says nothing secret and stays.
    pub(crate) fn mask(text: &str) -> String {
        let mut masked = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find("://") {
            let (before, after) = rest.split_at(at + 3);
            masked.push_str(before);
            let end = after
                .find(|c: char| c == '/' || c.is_whitespace() || c == '\'' || c == '"')
                .unwrap_or(after.len());
            rest = after;
            if let Some(user) = after[..end].rfind('@') {
                let web = before.ends_with("http://") || before.ends_with("https://");
                if web || after[..user].contains(':') {
                    masked.push_str("***");
                    rest = &after[user..];
                }
            }
        }
        masked.push_str(rest);
        masked
    }
}

#[cfg(test)]
#[path = "url_credentials_tests.rs"]
mod tests;
