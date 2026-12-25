/// What a command printed and nobody read yet: the end of it, when it is a lot.
#[derive(Default)]
pub(super) struct UnreadOutput {
    bytes: Vec<u8>,
    is_cut: bool,
}

impl UnreadOutput {
    /// What reaches the model of one tool call, with room for what is said about it.
    pub(super) const MAX_BYTES: usize = 28_000;

    pub(super) fn add(&mut self, printed: &[u8]) {
        self.bytes.extend_from_slice(printed);
        let extra = self.bytes.len().saturating_sub(Self::MAX_BYTES);
        if extra > 0 {
            self.bytes.drain(..extra);
            self.is_cut = true;
        }
    }

    /// The text, and whether some was left out before it. A character that is half printed stays
    /// for the next time.
    pub(super) fn take(&mut self) -> (String, bool) {
        let whole = match std::str::from_utf8(&self.bytes) {
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            _ => self.bytes.len(),
        };
        let rest = self.bytes.split_off(whole);
        let bytes = std::mem::replace(&mut self.bytes, rest);
        let text = String::from_utf8_lossy(&bytes).into_owned();
        (text, std::mem::take(&mut self.is_cut))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_is_read_once() {
        let mut output = UnreadOutput::default();
        output.add(b"one ");
        output.add(b"two");

        assert_eq!(output.take(), ("one two".into(), false));
        assert_eq!(output.take(), (String::new(), false));
    }

    #[test]
    fn a_character_in_two_pieces_is_read_whole() {
        let mut output = UnreadOutput::default();
        output.add(b"a\xc3");
        let before = output.take();
        output.add(b"\xb1o");

        assert_eq!((before.0.as_str(), output.take().0.as_str()), ("a", "ño"));
    }

    #[test]
    fn only_the_end_of_a_lot_is_kept() {
        let mut output = UnreadOutput::default();
        output.add(&[b'a'; UnreadOutput::MAX_BYTES]);
        output.add(b"end");

        let (text, is_cut) = output.take();

        assert!(text.ends_with("aend") && is_cut);
        assert_eq!(text.len(), UnreadOutput::MAX_BYTES);
    }
}
