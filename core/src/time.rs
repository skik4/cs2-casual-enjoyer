//! Time as the core sees it: a value handed in, never read from a clock.

/// A moment, in milliseconds since the Unix epoch. The default is the epoch itself, which
/// stores use for "never".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnixMs(pub i64);

impl UnixMs {
    /// The moment `seconds` after the epoch, as Steam's tokens give their expiry.
    #[must_use]
    pub const fn from_secs(seconds: i64) -> Self {
        Self(seconds.saturating_mul(1000))
    }
}
