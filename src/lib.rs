//! Name VOID when a lifted NMEA measurement is marked invalid.
//!
//! The caller lifts first and passes status facts. This crate does not parse
//! NMEA. Status `V` or `no_fix` true is [`Verdict::Void`]. Status `A` with
//! `no_fix` not true is [`Verdict::Live`]. Disagreeing inputs are a refusal.
//! Missing status and missing `no_fix` is a refusal, not VOID.
//!
//! VOID is distinct from quiet, not-reporting, reject, and a missing sentence.
//!
//! ```
//! use nmea_void::{classify, Verdict};
//!
//! assert_eq!(classify(Some("V"), None), Ok(Verdict::Void));
//! assert_eq!(classify(Some("A"), Some(false)), Ok(Verdict::Live));
//! assert_eq!(classify(None, Some(true)), Ok(Verdict::Void));
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Wire name for an invalid measurement that arrived.
pub const VOID: &str = "VOID";
/// Wire name for a lifted measurement that is marked valid.
pub const LIVE: &str = "LIVE";
/// `honest-silence` name for a stream with no frame inside the staleness bound.
/// This crate does not emit this name. VOID is a different arrival.
pub const NOT_REPORTING: &str = "NOT-REPORTING";
/// `honest-silence` name for a certified unchanged reading. Quiet is not VOID.
pub const UNCHANGED_CERTIFIED: &str = "UNCHANGED-CERTIFIED";

/// Success verdict after lifted status facts are classified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// The measurement arrived and was marked invalid.
    Void,
    /// The measurement arrived and was marked valid.
    Live,
}

impl Verdict {
    /// Stable name: `VOID` or `LIVE`.
    pub const fn code(self) -> &'static str {
        match self {
            Verdict::Void => VOID,
            Verdict::Live => LIVE,
        }
    }

    /// True when the verdict is VOID.
    pub const fn is_void(self) -> bool {
        matches!(self, Verdict::Void)
    }

    /// True when the verdict is LIVE.
    pub const fn is_live(self) -> bool {
        matches!(self, Verdict::Live)
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Why classification was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoidError {
    /// Status and `no_fix` were both absent. That is not VOID.
    MissingFacts,
    /// Status was absent and `no_fix` was false. That is not LIVE and not VOID.
    MissingStatus,
    /// Status `V` with `no_fix` false, or status `A` with `no_fix` true.
    Disagree,
    /// Status letter was not `A` or `V`.
    UnknownStatus(String),
}

impl fmt::Display for VoidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VoidError::MissingFacts => write!(f, "missing status and missing no_fix"),
            VoidError::MissingStatus => write!(f, "missing status"),
            VoidError::Disagree => write!(f, "status and no_fix disagree"),
            VoidError::UnknownStatus(letter) => write!(f, "unknown status {letter}"),
        }
    }
}

impl std::error::Error for VoidError {}

/// Classify lifted status facts.
///
/// Pass `status` when the lifter emitted `rmc_status`, `gll_status`, or
/// `mwv_status`. Pass `no_fix` as `Some(true)` when the lifter emitted
/// `no_fix`. Pass `None` for a fact that was not present.
///
/// Status `V` or `no_fix` true is [`Verdict::Void`]. Status `A` with
/// `no_fix` not true is [`Verdict::Live`]. Disagreeing inputs return
/// [`VoidError::Disagree`]. Missing status and missing `no_fix` return
/// [`VoidError::MissingFacts`], not VOID.
///
/// For a GGA sentence use [`classify_quality`].
///
/// A rejected lift is out of scope. The caller must not pass a reject as
/// VOID.
pub fn classify(status: Option<&str>, no_fix: Option<bool>) -> Result<Verdict, VoidError> {
    let status_void = match status {
        None => None,
        Some("V") => Some(true),
        Some("A") => Some(false),
        Some(letter) => return Err(VoidError::UnknownStatus(letter.to_string())),
    };

    match (status_void, no_fix) {
        (None, None) => Err(VoidError::MissingFacts),
        (Some(true), Some(false)) | (Some(false), Some(true)) => Err(VoidError::Disagree),
        (Some(true), _) | (_, Some(true)) => Ok(Verdict::Void),
        (Some(false), Some(false) | None) => Ok(Verdict::Live),
        (None, Some(false)) => Err(VoidError::MissingStatus),
    }
}

/// A GGA fix quality number outside 0 through 8. Neither LIVE nor VOID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UnknownQuality(pub i64);

impl fmt::Display for UnknownQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown GGA fix quality {}", self.0)
    }
}

impl std::error::Error for UnknownQuality {}

/// Classify a GGA sentence from its `fix_quality` fact.
///
/// GGA carries a quality number and no status letter, so [`classify`] can
/// name its void but never its fix.
///
/// Qualities 1 through 5 are satellite fixes and are [`Verdict::Live`].
/// Quality 0 is no fix. Qualities 6, 7, and 8 are estimated, typed in by hand,
/// and simulated: a position was sent, but no satellite measured it. Those are
/// [`Verdict::Void`], matching RMC, where NMEA sets status `V` for the
/// estimated, manual, and simulator modes.
///
/// ```
/// use nmea_void::{classify_quality, Verdict};
///
/// assert_eq!(classify_quality(1), Ok(Verdict::Live));
/// assert_eq!(classify_quality(0), Ok(Verdict::Void));
/// assert_eq!(classify_quality(8), Ok(Verdict::Void)); // simulator
/// assert!(classify_quality(9).is_err());
/// ```
pub const fn classify_quality(quality: i64) -> Result<Verdict, UnknownQuality> {
    match quality {
        1..=5 => Ok(Verdict::Live),
        0 | 6..=8 => Ok(Verdict::Void),
        other => Err(UnknownQuality(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_v_is_void() {
        assert_eq!(classify(Some("V"), None), Ok(Verdict::Void));
        assert_eq!(Verdict::Void.code(), VOID);
        assert!(Verdict::Void.is_void());
        assert!(!Verdict::Void.is_live());
    }

    #[test]
    fn status_a_is_live() {
        assert_eq!(classify(Some("A"), None), Ok(Verdict::Live));
        assert_eq!(classify(Some("A"), Some(false)), Ok(Verdict::Live));
        assert_eq!(Verdict::Live.code(), LIVE);
        assert!(Verdict::Live.is_live());
        assert!(!Verdict::Live.is_void());
    }

    #[test]
    fn no_fix_true_is_void() {
        assert_eq!(classify(None, Some(true)), Ok(Verdict::Void));
        assert_eq!(classify(Some("V"), Some(true)), Ok(Verdict::Void));
    }

    #[test]
    fn missing_status_and_missing_no_fix_is_refused() {
        assert_eq!(classify(None, None), Err(VoidError::MissingFacts));
        assert_ne!(classify(None, None), Ok(Verdict::Void));
    }

    #[test]
    fn missing_status_with_no_fix_false_is_refused() {
        assert_eq!(classify(None, Some(false)), Err(VoidError::MissingStatus));
    }

    #[test]
    fn v_plus_no_fix_false_disagrees() {
        assert_eq!(classify(Some("V"), Some(false)), Err(VoidError::Disagree));
    }

    #[test]
    fn a_plus_no_fix_true_disagrees() {
        assert_eq!(classify(Some("A"), Some(true)), Err(VoidError::Disagree));
    }

    #[test]
    fn unknown_status_is_refused() {
        assert_eq!(
            classify(Some("X"), None),
            Err(VoidError::UnknownStatus("X".into()))
        );
        assert_eq!(
            classify(Some("v"), None),
            Err(VoidError::UnknownStatus("v".into()))
        );
        assert_eq!(
            classify(Some(""), None),
            Err(VoidError::UnknownStatus(String::new()))
        );
    }

    #[test]
    fn void_is_not_not_reporting() {
        assert_ne!(VOID, NOT_REPORTING);
        assert_ne!(VOID, UNCHANGED_CERTIFIED);
        assert_ne!(Verdict::Void.code(), NOT_REPORTING);
        assert_ne!(Verdict::Live.code(), UNCHANGED_CERTIFIED);
        assert_eq!(NOT_REPORTING, "NOT-REPORTING");
        assert_eq!(UNCHANGED_CERTIFIED, "UNCHANGED-CERTIFIED");
    }

    #[test]
    fn errors_are_distinct() {
        assert_ne!(VoidError::MissingFacts, VoidError::MissingStatus);
        assert_ne!(VoidError::MissingFacts, VoidError::Disagree);
        assert_eq!(
            VoidError::MissingFacts.to_string(),
            "missing status and missing no_fix"
        );
        assert_eq!(
            VoidError::Disagree.to_string(),
            "status and no_fix disagree"
        );
    }
}
