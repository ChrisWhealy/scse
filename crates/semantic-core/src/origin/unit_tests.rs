use super::*;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn actor_rules() {
    assert!(ActorRef::new("fixture:operator").is_ok());
    for bad in ["", "operator", ":x", "x:", "a b:c", "a:b\n", "a:\u{7}"] {
        assert_eq!(ActorRef::new(bad), Err(FormatError::BadActor), "{bad:?}");
    }
    assert!(ActorRef::new(format!("a:{}", "b".repeat(MAX_URI_BYTES))).is_err());
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn timestamp_accepts_valid_times() {
    for good in [
        "2026-12-31T23:59:59Z",
        "2024-02-29T00:00:00Z",
        "2000-02-29T12:00:00Z",
        "0001-01-01T00:00:00Z",
    ] {
        assert!(Timestamp::new(good).is_ok(), "{good}");
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn timestamp_rejects_invalid_times() {
    for bad in [
        "2026-12-31T23:59:59",
        "2026-12-31 23:59:59Z",
        "2026-12-31T23:59:59+00:00",
        "2026-12-31T23:59:59.5Z",
        "2026-12-31T24:00:00Z",
        "2026-12-31T23:60:00Z",
        "2026-12-31T23:59:60Z",
        "2026-13-01T00:00:00Z",
        "2026-00-10T00:00:00Z",
        "2026-02-29T00:00:00Z",
        "1900-02-29T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-1-01T000:00:00Z",
        "+026-12-31T23:59:59Z",
        "",
    ] {
        assert_eq!(Timestamp::new(bad), Err(FormatError::BadTimestamp), "{bad}");
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn origin_keeps_its_parts() {
    let origin = Origin::new(
        ActorRef::new("fixture:operator").unwrap(),
        OriginMethod::Manual,
        Timestamp::new("2026-01-01T00:00:00Z").unwrap(),
    );
    assert_eq!(origin.actor().key(), "fixture:operator");
    assert_eq!(origin.method(), OriginMethod::Manual);
    assert_eq!(origin.recorded_at().as_str(), "2026-01-01T00:00:00Z");
}
