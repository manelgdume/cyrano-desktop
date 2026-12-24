use std::time::Instant;

/// How long the model thought before it started to answer, counted from the start of the
/// reply. Without a clear end, thinking lasts as long as the reply.
pub(crate) struct ThinkingTimer {
    started: Instant,
    has_thought: bool,
    ended_after_ms: Option<u64>,
}

impl ThinkingTimer {
    pub(crate) fn start() -> Self {
        Self {
            started: Instant::now(),
            has_thought: false,
            ended_after_ms: None,
        }
    }

    /// Notes that some thinking arrived.
    pub(crate) fn think(&mut self) {
        self.has_thought = true;
    }

    pub(crate) fn has_thought(&self) -> bool {
        self.has_thought
    }

    /// The answer began. Only the first end after some thinking counts.
    pub(crate) fn end(&mut self) {
        if self.has_thought && self.ended_after_ms.is_none() {
            self.ended_after_ms = Some(self.elapsed_ms());
        }
    }

    /// `None` when the model did not think.
    pub(crate) fn duration_ms(&self) -> Option<u64> {
        self.has_thought
            .then(|| self.ended_after_ms.unwrap_or_else(|| self.elapsed_ms()))
    }

    fn elapsed_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }
}

#[cfg(test)]
impl ThinkingTimer {
    /// As if `time` had gone by.
    pub(crate) fn pass(&mut self, time: std::time::Duration) {
        self.started -= time;
    }
}

#[cfg(test)]
#[path = "thinking_timer_tests.rs"]
mod tests;
