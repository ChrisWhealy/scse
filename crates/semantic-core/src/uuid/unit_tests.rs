use super::*;
use crate::hash::sha256;

const MAP_ID: Uuid = Uuid::from_u128(1);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Builds the import-ID name defined in Appendix D of the specification.
fn import_name(input: &[u8], tag: &str, local: &str, ordinal: u32) -> Vec<u8> {
    let mut name = b"scse/import/v1\0".to_vec();
    name.extend_from_slice(&sha256(input));
    for part in [tag, local] {
        name.extend_from_slice(&u32::try_from(part.len()).unwrap().to_be_bytes());
        name.extend_from_slice(part.as_bytes());
    }
    name.extend_from_slice(&ordinal.to_be_bytes());
    name
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
fn import_id(tag: &str, local: &str, ordinal: u32) -> String {
    Uuid::new_v5(&MAP_ID, &import_name(b"{}", tag, local, ordinal)).to_string()
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn text_round_trip() {
    let text = "d9c7cd40-11bf-5343-a58e-7b90e55485a2";
    assert_eq!(text.parse::<Uuid>().unwrap().to_string(), text);
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn rejects_noncanonical_text() {
    for bad in [
        "D9C7CD40-11BF-5343-A58E-7B90E55485A2",
        "d9c7cd4011bf5343a58e7b90e55485a2",
        "d9c7cd40-11bf-5343-a58e-7b90e55485a",
        "d9c7cd40-11bf-5343-a58e-7b90e55485a2 ",
        "g9c7cd40-11bf-5343-a58e-7b90e55485a2",
        "",
    ] {
        assert_eq!(bad.parse::<Uuid>(), Err(FormatError::BadUuid), "{bad:?}");
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn orders_by_bytes() {
    assert!(Uuid::from_u128(2) > Uuid::from_u128(1));
    assert!(Uuid::from_u128(1 << 64) > Uuid::from_u128(u64::MAX.into()));
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn rfc_9562_example() {
    let dns: Uuid = "6ba7b810-9dad-11d1-80b4-00c04fd430c8".parse().unwrap();
    assert_eq!(
        Uuid::new_v5(&dns, b"www.example.com").to_string(),
        "2ed6657d-e927-568b-95e1-2665a8aea6a2"
    );
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn appendix_d_first_vectors() {
    assert_eq!(import_id("topic", "t", 0), "d9c7cd40-11bf-5343-a58e-7b90e55485a2");
    assert_eq!(import_id("statement", "t", 0), "140fe0e9-71ef-552a-874f-44f090c216b7");
    assert_eq!(import_id("item_key", "t", 0), "1aa244eb-1ad2-5b7b-85b2-d25202c25865");
    assert_eq!(import_id("indicator", "t", 0), "8a48bce6-db21-586d-8ec7-93a9be7295f9");
    assert_eq!(import_id("locator", "t", 0), "b632efe6-e989-58f9-9206-089414d930e7");
    assert_eq!(import_id("denotation", "t", 0), "1b8010cf-4378-51bd-8b4f-5d553669c74c");
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn appendix_d_ordinal_and_multibyte_vectors() {
    assert_eq!(import_id("indicator", "t", 1), "42332be1-0328-57fd-a084-042bc7f9d888");
    assert_eq!(import_id("locator", "t", 2), "3a630f2a-bc0c-5673-9586-64a3daec385e");
    assert_eq!(import_id("topic", "café", 0), "70283628-452b-56bc-aaeb-d21a781b5ab9");
    assert_eq!(import_id("indicator", "café", 1), "32d27070-e909-5df3-87a9-76b0e9099f85");
}
