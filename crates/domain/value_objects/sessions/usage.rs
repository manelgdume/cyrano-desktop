use serde::{Deserialize, Serialize};

/// Tokens one request used. Each token is in one count only: providers that include what they
/// cached in their input count have it taken out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Usage {
    /// Read at the full price: neither from the cache nor written to it.
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
}

impl Usage {
    /// For providers whose `prompt_tokens` include the cached ones.
    pub fn from_prompt(
        prompt_tokens: u64,
        cache_read_tokens: u64,
        cache_write_tokens: u64,
        output_tokens: u64,
    ) -> Self {
        Self {
            input_tokens: prompt_tokens
                .saturating_sub(cache_read_tokens)
                .saturating_sub(cache_write_tokens),
            output_tokens,
            cache_read_tokens,
            cache_write_tokens,
        }
    }

    /// Everything the model read, wherever it was.
    pub fn prompt_tokens(&self) -> u64 {
        self.input_tokens + self.cache_read_tokens + self.cache_write_tokens
    }

    /// Tokens the next request starts from: what was read plus what was written.
    pub fn context_tokens(&self) -> u64 {
        self.prompt_tokens() + self.output_tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cached_token_is_counted_once() {
        let usage = Usage::from_prompt(12_000, 4_000, 7_000, 50);

        assert_eq!(usage.input_tokens, 1_000);
        assert_eq!((usage.prompt_tokens(), usage.context_tokens()), (12_000, 12_050));
    }

    #[test]
    fn a_provider_that_caches_more_than_it_read_does_not_break_the_count() {
        assert_eq!(Usage::from_prompt(10, 20, 0, 1).input_tokens, 0);
    }
}
