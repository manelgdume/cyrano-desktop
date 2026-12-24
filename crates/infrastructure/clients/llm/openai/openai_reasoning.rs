use cyrano_domain::value_objects::Effort;

/// The reasoning settings of one attempt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct OpenAiReasoning {
    pub(super) effort: Option<&'static str>,
    pub(super) summary: bool,
    /// `service_tier: priority` (Fast mode).
    pub(super) priority: bool,
    /// `context_management` compaction threshold.
    pub(super) compact_at: Option<u64>,
}

impl OpenAiReasoning {
    /// A smaller request after a 400 that names reasoning, or `None` if nothing is left
    /// to drop.
    pub(super) fn relax(self, error: &str) -> Option<Self> {
        let error = error.to_ascii_lowercase();
        if self.priority && (error.contains("service_tier") || error.contains("service tier")) {
            return Some(Self {
                priority: false,
                ..self
            });
        }
        if self.compact_at.is_some() && (error.contains("context_management") || error.contains("compact")) {
            return Some(Self {
                compact_at: None,
                ..self
            });
        }
        if self.summary && (error.contains("summary") || error.contains("verif")) {
            return Some(Self {
                summary: false,
                ..self
            });
        }
        if self.effort.is_some() && (error.contains("reasoning") || error.contains("effort")) {
            let effort = match self.effort {
                Some("max") => Some("xhigh"),
                Some("xhigh") => Some("high"),
                _ => None,
            };
            return Some(Self {
                effort,
                summary: self.summary && effort.is_some(),
                ..self
            });
        }
        None
    }

    pub(super) fn effort_name(effort: Effort) -> &'static str {
        match effort {
            Effort::Off => "none",
            Effort::Minimal => "minimal",
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::XHigh => "xhigh",
            Effort::Max => "max",
        }
    }
}

#[cfg(test)]
#[path = "openai_reasoning_tests.rs"]
mod tests;
