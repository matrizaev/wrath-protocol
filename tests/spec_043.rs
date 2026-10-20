//! SPEC-071 stand-state body fixtures and arbitrary-input checks.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::social::{
    CmsgStandStateChange, SmsgStandStateUpdate, SocialError,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn stand_state_request_literal_is_raw_u32() {
    let bytes = fixture(include_str!(
        "fixtures/spec_043/stand-state-request-u32.hex"
    ));
    let expected = CmsgStandStateChange {
        animation_state: 0x1122_3344,
    };

    assert_eq!(CmsgStandStateChange::OPCODE, 0x0101);
    assert_eq!(CmsgStandStateChange::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(matches!(
            CmsgStandStateChange::decode_body(&bytes[..end]),
            Err(SocialError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        CmsgStandStateChange::decode_body(&trailing),
        Err(SocialError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn stand_state_update_literal_preserves_unknown_octet() {
    let bytes = fixture(include_str!("fixtures/spec_043/stand-state-update-u8.hex"));
    let expected = SmsgStandStateUpdate { state: 0xFE };

    assert_eq!(SmsgStandStateUpdate::OPCODE, 0x029D);
    assert_eq!(SmsgStandStateUpdate::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert!(matches!(
        SmsgStandStateUpdate::decode_body(&[]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgStandStateUpdate::decode_body(&[0xFE, 0x00]),
        Err(SocialError::Read(ReadError::TrailingBytes { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_stand_state_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..16)) {
        if let Ok(message) = CmsgStandStateChange::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgStandStateUpdate::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 1);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
