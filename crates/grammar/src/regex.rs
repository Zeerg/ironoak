/// A regular byte pattern. Ranges include both endpoints.
/// Empty sequences match empty input. Empty choices and byte sets match nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Regex {
    Empty,
    Literal(Vec<u8>),
    Bytes(Vec<(u8, u8)>),
    Sequence(Vec<Regex>),
    Choice(Vec<Regex>),
    Repeat {
        pattern: Box<Regex>,
        min: usize,
        max: Option<usize>,
    },
}

impl Regex {
    pub(crate) fn minimum_len(&self) -> Option<usize> {
        match self {
            Self::Empty => Some(0),
            Self::Literal(bytes) => Some(bytes.len()),
            Self::Bytes(ranges) => ranges.iter().any(|&(a, b)| a <= b).then_some(1),
            Self::Sequence(parts) => parts.iter().try_fold(0usize, |len, part| {
                Some(len.saturating_add(part.minimum_len()?))
            }),
            Self::Choice(parts) => parts.iter().filter_map(Self::minimum_len).min(),
            Self::Repeat { min: 0, .. } => Some(0),
            Self::Repeat { pattern, min, .. } => {
                pattern.minimum_len().map(|len| len.saturating_mul(*min))
            }
        }
    }

    pub fn literal(bytes: impl AsRef<[u8]>) -> Self {
        Self::Literal(bytes.as_ref().to_vec())
    }

    pub fn byte(byte: u8) -> Self {
        Self::range(byte, byte)
    }

    pub fn bytes(bytes: impl AsRef<[u8]>) -> Self {
        Self::Bytes(bytes.as_ref().iter().map(|&byte| (byte, byte)).collect())
    }

    pub fn range(first: u8, last: u8) -> Self {
        Self::Bytes(vec![(first, last)])
    }

    pub fn sequence(patterns: impl IntoIterator<Item = Self>) -> Self {
        Self::Sequence(patterns.into_iter().collect())
    }

    pub fn choice(patterns: impl IntoIterator<Item = Self>) -> Self {
        Self::Choice(patterns.into_iter().collect())
    }

    /// Repeats between `min` and `max` times. `None` means no upper bound.
    pub fn repeat(self, min: usize, max: Option<usize>) -> Self {
        Self::Repeat {
            pattern: Box::new(self),
            min,
            max,
        }
    }

    pub fn optional(self) -> Self {
        self.repeat(0, Some(1))
    }

    pub fn zero_or_more(self) -> Self {
        self.repeat(0, None)
    }

    pub fn one_or_more(self) -> Self {
        self.repeat(1, None)
    }
}
