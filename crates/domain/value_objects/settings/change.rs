/// What an update does to a value that can also be unset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Change<T> {
    /// The stored value stays.
    #[default]
    Keep,
    /// Back to the default: nothing stored.
    Reset,
    Set(T),
}

impl<T> Change<T> {
    /// For a value that can not be unset: a new one, or the stored one stays.
    pub fn set_or_keep(value: Option<T>) -> Self {
        value.map_or(Self::Keep, Self::Set)
    }

    pub fn apply_to(self, stored: &mut Option<T>) {
        match self {
            Self::Keep => {}
            Self::Reset => *stored = None,
            Self::Set(value) => *stored = Some(value),
        }
    }

    /// A new value that means nothing (a blank name, a zero limit) resets instead of being stored.
    pub fn reset_if(self, means_nothing: impl FnOnce(&T) -> bool) -> Self {
        match self {
            Self::Set(value) if means_nothing(&value) => Self::Reset,
            change => change,
        }
    }

    pub fn map<U>(self, convert: impl FnOnce(T) -> U) -> Change<U> {
        match self {
            Self::Keep => Change::Keep,
            Self::Reset => Change::Reset,
            Self::Set(value) => Change::Set(convert(value)),
        }
    }

    pub fn try_map<U, E>(self, convert: impl FnOnce(T) -> Result<U, E>) -> Result<Change<U>, E> {
        Ok(match self {
            Self::Keep => Change::Keep,
            Self::Reset => Change::Reset,
            Self::Set(value) => Change::Set(convert(value)?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_resets_or_sets_the_stored_value() {
        let mut stored = Some(1);
        Change::Keep.apply_to(&mut stored);
        assert_eq!(stored, Some(1));
        Change::Set(2).apply_to(&mut stored);
        assert_eq!(stored, Some(2));
        Change::Reset.apply_to(&mut stored);
        assert_eq!(stored, None);
    }

    #[test]
    fn without_a_new_value_the_stored_one_stays() {
        assert_eq!(Change::set_or_keep(Some(1)), Change::Set(1));
        assert_eq!(Change::<u8>::set_or_keep(None), Change::Keep);
    }

    #[test]
    fn a_value_that_means_nothing_resets() {
        assert_eq!(Change::Set("").reset_if(|name| name.is_empty()), Change::Reset);
        assert_eq!(
            Change::Set("a").reset_if(|name| name.is_empty()),
            Change::Set("a")
        );
        assert_eq!(
            Change::<&str>::Keep.reset_if(|name| name.is_empty()),
            Change::Keep
        );
    }

    #[test]
    fn converts_only_a_new_value() {
        assert_eq!(Change::Set("7").try_map(str::parse::<u8>), Ok(Change::Set(7)));
        assert_eq!(Change::Reset.try_map(str::parse::<u8>), Ok(Change::Reset));
        assert_eq!(Change::Keep.map(u64::from as fn(u32) -> u64), Change::Keep);
    }

    #[test]
    fn a_new_value_that_cannot_be_converted_gives_its_error() {
        let result = Change::Set("x").try_map(str::parse::<u8>);
        assert_eq!(result, Err("x".parse::<u8>().unwrap_err()));
    }
}
