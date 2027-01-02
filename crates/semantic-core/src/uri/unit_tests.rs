use super::*;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn accepts_common_forms() {
    for good in [
        "http://example.org/a?b=c#d",
        "urn:isbn:0451450523",
        "https://example.org/caf%C3%A9",
        "HTTP://Example.ORG/",
        "tag:example.org,2026:x",
    ] {
        assert_eq!(AsciiUri::new(good).unwrap().as_str(), good);
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn rejects_bad_forms() {
    for bad in [
        "",
        "example.org/path",
        "1http://x",
        "http:",
        "http://a b",
        "http://a\tb",
        "http://example.org/caf\u{e9}",
        "http://a/%zz",
        "http://a/%4",
        "http://a/<x>",
        "http://a/\"x\"",
    ] {
        assert!(AsciiUri::new(bad).is_err(), "{bad:?}");
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn keeps_case_and_escapes() {
    assert_eq!(AsciiUri::new("HTTP://A/%7e").unwrap().as_str(), "HTTP://A/%7e");
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn enforces_length_limit() {
    let at_limit = format!("x:{}", "a".repeat(MAX_URI_BYTES - 2));
    assert!(AsciiUri::new(at_limit.clone()).is_ok());
    assert!(AsciiUri::new(format!("{at_limit}a")).is_err());
}
