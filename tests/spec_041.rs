//! SPEC-041 native-backed gossip-open and gossip-close body tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::Guid;
use wrath_protocol::world::messages::gossip::{CmsgGossipHello, GossipError, SmsgGossipComplete};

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
fn gossip_hello_literal_matches_native_full_guid_body() {
    let bytes = fixture(include_str!("fixtures/spec_041/gossip-hello-guid.hex"));
    let expected = CmsgGossipHello::new(Guid::new(0x0102_0304_0506_0708));

    assert_eq!(CmsgGossipHello::OPCODE, 0x017B);
    assert_eq!(expected.guid(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(CmsgGossipHello::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 8);
    assert_eq!(expected.encode_body().unwrap(), bytes);

    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(matches!(
            CmsgGossipHello::decode_body(prefix),
            Err(GossipError::Read(ReadError::Truncated { .. }))
        ));
    }

    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        CmsgGossipHello::decode_body(&trailing),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn gossip_complete_literal_is_exactly_empty() {
    let bytes = fixture(include_str!("fixtures/spec_041/gossip-complete-empty.hex"));
    let expected = SmsgGossipComplete::new();

    assert_eq!(SmsgGossipComplete::OPCODE, 0x017E);
    assert_eq!(SmsgGossipComplete::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 0);
    assert_eq!(expected.encode_body(), bytes);
    assert!(matches!(
        SmsgGossipComplete::decode_body(&[0x00]),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_gossip_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..32)) {
        match CmsgGossipHello::decode_body(&bytes) {
            Ok(message) => {
                prop_assert_eq!(bytes.len(), 8);
                let encoded = message.encode_body().expect("decoded message encodes");
                prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            }
            Err(_) => prop_assert!(bytes.len() != 8),
        }

        match SmsgGossipComplete::decode_body(&bytes) {
            Ok(message) => {
                prop_assert!(bytes.is_empty());
                let encoded = message.encode_body();
                prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            }
            Err(_) => prop_assert!(!bytes.is_empty()),
        }
    }
}
