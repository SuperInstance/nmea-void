use nmea_void::{classify, Verdict, VoidError, LIVE, NOT_REPORTING, UNCHANGED_CERTIFIED, VOID};

/// Local `nmea-lift` on RMC status `V` emits `rmc_status` `V` and omits
/// position, speed, and course. This crate consumes that status letter.
#[test]
fn rmc_status_v_is_void() {
    let rmc_status = Some("V");
    assert_eq!(classify(rmc_status, None), Ok(Verdict::Void));
    assert_eq!(classify(rmc_status, None).unwrap().code(), VOID);
}

/// Local `nmea-course` emits `gll_status`. Status `V` omits the measurement
/// facts.
#[test]
fn gll_status_v_is_void() {
    let gll_status = Some("V");
    assert_eq!(classify(gll_status, None), Ok(Verdict::Void));
}

/// Local `nmea-mwv` emits `mwv_status`. Status `V` omits the measurement
/// facts.
#[test]
fn mwv_status_v_is_void() {
    let mwv_status = Some("V");
    assert_eq!(classify(mwv_status, None), Ok(Verdict::Void));
}

/// Local `nmea-lift` on GGA quality 0 emits `no_fix` and omits position.
#[test]
fn no_fix_is_void() {
    assert_eq!(classify(None, Some(true)), Ok(Verdict::Void));
}

#[test]
fn status_a_is_live() {
    assert_eq!(classify(Some("A"), None), Ok(Verdict::Live));
    assert_eq!(classify(Some("A"), Some(false)), Ok(Verdict::Live));
    assert_eq!(classify(Some("A"), Some(false)).unwrap().code(), LIVE);
}

#[test]
fn missing_status_is_refused() {
    assert_eq!(classify(None, None), Err(VoidError::MissingFacts));
    assert_eq!(classify(None, Some(false)), Err(VoidError::MissingStatus));
    assert_ne!(classify(None, None), Ok(Verdict::Void));
}

#[test]
fn v_plus_no_fix_false_disagreement_is_refused() {
    assert_eq!(classify(Some("V"), Some(false)), Err(VoidError::Disagree));
    assert_ne!(classify(Some("V"), Some(false)), Ok(Verdict::Void));
    assert_ne!(classify(Some("V"), Some(false)), Ok(Verdict::Live));
}

#[test]
fn a_plus_no_fix_true_disagreement_is_refused() {
    assert_eq!(classify(Some("A"), Some(true)), Err(VoidError::Disagree));
}

#[test]
fn void_is_not_not_reporting() {
    let verdict = classify(Some("V"), None).unwrap();
    assert_eq!(verdict, Verdict::Void);
    assert_eq!(verdict.code(), VOID);
    assert_ne!(verdict.code(), NOT_REPORTING);
    assert_ne!(VOID, NOT_REPORTING);
    assert_ne!(VOID, UNCHANGED_CERTIFIED);
}

#[test]
fn agreeing_v_and_no_fix_true_is_void() {
    assert_eq!(classify(Some("V"), Some(true)), Ok(Verdict::Void));
}

#[test]
fn rmc_gll_mwv_status_a_is_live() {
    assert_eq!(classify(Some("A"), None), Ok(Verdict::Live));
}

#[test]
fn unknown_status_is_not_void() {
    assert!(matches!(
        classify(Some("N"), None),
        Err(VoidError::UnknownStatus(_))
    ));
    assert_ne!(classify(Some("N"), None), Ok(Verdict::Void));
}
