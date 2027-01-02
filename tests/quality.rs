use nmea_void::{classify, classify_quality, UnknownQuality, Verdict, VoidError};

#[test]
fn satellite_fixes_are_live_and_nothing_else_is() {
    for q in -2..=20 {
        let want = match q {
            1..=5 => Ok(Verdict::Live),
            0 | 6..=8 => Ok(Verdict::Void),
            _ => Err(UnknownQuality(q)),
        };
        assert_eq!(classify_quality(q), want, "quality {q}");
    }
    for q in [i64::MIN, i64::MAX] {
        assert_eq!(classify_quality(q), Err(UnknownQuality(q)));
    }
}

/// `no_fix` is emitted for quality 0, so both calls must call that VOID.
#[test]
fn quality_zero_agrees_with_no_fix() {
    assert_eq!(classify_quality(0), Ok(Verdict::Void));
    assert_eq!(classify(None, Some(true)), Ok(Verdict::Void));
}

/// The older call keeps its answers: without a status letter it names no fix.
#[test]
fn classify_is_unchanged_for_a_sentence_without_status() {
    assert_eq!(classify(None, Some(false)), Err(VoidError::MissingStatus));
}

#[test]
fn the_error_names_the_number() {
    assert_eq!(UnknownQuality(9).to_string(), "unknown GGA fix quality 9");
}
