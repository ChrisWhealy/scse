use super::*;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn nil_is_rejected() {
    assert_eq!(ProxyId::new(Uuid::NIL), Err(FormatError::NilId));
    assert_eq!("00000000-0000-0000-0000-000000000000".parse::<MapId>(), Err(FormatError::NilId));
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn parse_and_display_agree() {
    let text = "00000000-0000-0000-0000-000000000001";
    assert_eq!(text.parse::<TxId>().unwrap().to_string(), text);
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn ids_order_like_their_uuids() {
    let low = ProxyId::new(Uuid::from_u128(1)).unwrap();
    let high = ProxyId::new(Uuid::from_u128(2)).unwrap();
    assert!(low < high);
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn revision_steps_are_checked() {
    assert_eq!(Revision::GENESIS.next(), Some(Revision(1)));
    assert_eq!(Revision::GENESIS.previous(), None);
    assert_eq!(Revision(u64::MAX).next(), None);
}
