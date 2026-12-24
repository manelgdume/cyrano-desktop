/// The two texts to compare and how many unchanged lines to keep around each change.
#[derive(Debug, Clone, Copy)]
pub struct CalculateLineDiffServiceRequest<'a> {
    pub old: &'a str,
    pub new: &'a str,
    pub context: usize,
}
