use super::*;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn language_subset() {
    for good in ["en", "en-gb", "zh-hant-tw", "de-1996", "abcdefgh"] {
        assert!(Text::new("x", Some(good.into())).is_ok(), "{good}");
    }
    for bad in ["", "e", "EN", "en-GB", "en_gb", "en-", "-en", "abcdefghi", "en-abcdefghi", "1a"] {
        assert_eq!(Text::new("x", Some(bad.into())), Err(FormatError::BadLanguage), "{bad}");
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn text_is_kept_byte_for_byte() {
    let input = "  Caf\u{e9}\u{301} \n";
    assert_eq!(Text::new(input, None).unwrap().text(), input);
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn text_length_limit() {
    assert!(Text::new("a".repeat(MAX_TEXT_BYTES), None).is_ok());
    assert!(Text::new("a".repeat(MAX_TEXT_BYTES + 1), None).is_err());
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn variants_never_compare_equal() {
    let datatype = AsciiUri::new("http://www.w3.org/2001/XMLSchema#integer").unwrap();
    let typed = Value::Typed(Typed::new("1", datatype).unwrap());
    assert_ne!(typed, Value::I64(1));
    assert_ne!(Value::Text(Text::new("1", None).unwrap()), Value::I64(1));
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn language_tag_is_part_of_equality() {
    let plain = Text::new("chat", None).unwrap();
    let french = Text::new("chat", Some("fr".into())).unwrap();
    assert_ne!(plain, french);
}
