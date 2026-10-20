//! SPEC-041 native-backed gossip-open and gossip-close body tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, Vector2, WireCString};
use wrath_protocol::world::messages::gossip::{
    CmsgGossipHello, CmsgGossipSelectOption, GossipError, GossipMenuEntry, GossipQuestEntry,
    NpcTextEmote, NpcTextRecord, SmsgGossipComplete, SmsgGossipMessage, SmsgGossipPoi,
    SmsgNpcTextUpdate, SmsgPlayerBindError,
};
use wrath_protocol::world::opcode::{CodecStatus, opcode_info};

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
fn npc_wont_talk_is_reviewed_catalog_only_for_build_12340() {
    let info = opcode_info(0x0181).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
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

#[test]
fn player_bind_error_native_handler_has_empty_body() {
    let bytes = fixture(include_str!(
        "fixtures/spec_041/player-bind-error-empty.hex"
    ));
    let expected = SmsgPlayerBindError::new();

    assert_eq!(SmsgPlayerBindError::OPCODE, 0x01B6);
    assert_eq!(SmsgPlayerBindError::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 0);
    assert_eq!(expected.encode_body(), bytes);
    assert!(matches!(
        SmsgPlayerBindError::decode_body(&[0x00]),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture strings are authored without interior NUL bytes"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture construction always supplies exactly eight records"
)]
fn npc_text_fixture_value() -> SmsgNpcTextUpdate {
    let mut texts = Vec::new();
    for index in 0..8 {
        let first = if index == 0 {
            b"A".as_slice()
        } else {
            b"".as_slice()
        };
        let second = if index == 0 {
            b"B".as_slice()
        } else {
            b"".as_slice()
        };
        let emotes = if index == 0 {
            [
                NpcTextEmote { delay: 1, emote: 2 },
                NpcTextEmote { delay: 3, emote: 4 },
                NpcTextEmote { delay: 5, emote: 6 },
            ]
        } else {
            [NpcTextEmote { delay: 0, emote: 0 }; 3]
        };
        texts.push(NpcTextRecord {
            probability: F32Bits::from_bits(if index == 0 { 0x3F00_0000 } else { 0 }),
            texts: [wire_string(first), wire_string(second)],
            language: if index == 0 { 0x1122_3344 } else { 0 },
            emotes,
        });
    }
    SmsgNpcTextUpdate {
        text_id: 0x1234_5678,
        texts: texts.try_into().unwrap(),
    }
}

#[test]
fn gossip_selection_literal_covers_optional_code_boundary() {
    let empty = fixture(include_str!(
        "fixtures/spec_041/gossip-select-option-empty.hex"
    ));
    let expected = CmsgGossipSelectOption {
        guid: Guid::new(0x0102_0304_0506_0708),
        menu_id: 0x1122_3344,
        gossip_list_id: 0x5566_7788,
        code: None,
    };
    assert_eq!(CmsgGossipSelectOption::OPCODE, 0x017C);
    assert_eq!(
        CmsgGossipSelectOption::decode_body(&empty).unwrap(),
        expected
    );
    assert_eq!(expected.encoded_body_len().unwrap(), empty.len());
    assert_eq!(expected.encode_body().unwrap(), empty);

    let coded = fixture(include_str!(
        "fixtures/spec_041/gossip-select-option-code.hex"
    ));
    let coded_expected = CmsgGossipSelectOption {
        code: Some(wire_string(b"pin")),
        ..expected
    };
    assert_eq!(
        CmsgGossipSelectOption::decode_body(&coded).unwrap(),
        coded_expected
    );
    assert_eq!(coded_expected.encoded_body_len().unwrap(), coded.len());
    assert_eq!(coded_expected.encode_body().unwrap(), coded);
    for end in 0..empty.len() {
        assert!(CmsgGossipSelectOption::decode_body(&empty[..end]).is_err());
    }
    for end in empty.len() + 1..coded.len() {
        assert!(CmsgGossipSelectOption::decode_body(&coded[..end]).is_err());
    }
    let mut trailing = coded;
    trailing.push(0xEE);
    assert!(matches!(
        CmsgGossipSelectOption::decode_body(&trailing),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn gossip_message_literal_covers_mixed_options_and_quests() {
    let bytes = fixture(include_str!("fixtures/spec_041/gossip-message-mixed.hex"));
    let expected = SmsgGossipMessage {
        guid: Guid::new(0x0102_0304_0506_0708),
        menu_id: 0x1122_3344,
        title_text_id: 0x5566_7788,
        gossips: vec![
            GossipMenuEntry {
                id: 0xAABB_CCDD,
                item_icon: 7,
                coded: true,
                money_required: 0x0102_0304,
                message: wire_string(b"Talk"),
                accept_text: wire_string(b"Pay"),
            },
            GossipMenuEntry {
                id: 9,
                item_icon: 2,
                coded: false,
                money_required: 0,
                message: wire_string(b"X"),
                accept_text: wire_string(b""),
            },
        ],
        quests: vec![GossipQuestEntry {
            quest_id: 0x1122,
            quest_icon: 3,
            level: 5,
            flags: 0xAABB_CCDD,
            repeatable: true,
            title: wire_string(b"Q"),
        }],
    };
    assert_eq!(SmsgGossipMessage::OPCODE, 0x017D);
    assert_eq!(SmsgGossipMessage::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGossipMessage::decode_body(&bytes[..end]).is_err());
    }
    let mut invalid_bool = bytes;
    invalid_bool[25] = 2;
    assert!(matches!(
        SmsgGossipMessage::decode_body(&invalid_bool),
        Err(GossipError::InvalidBoolean { .. })
    ));

    let empty = fixture(include_str!("fixtures/spec_041/gossip-message-empty.hex"));
    let empty_expected = SmsgGossipMessage {
        guid: Guid::default(),
        menu_id: 0,
        title_text_id: 0,
        gossips: Vec::new(),
        quests: Vec::new(),
    };
    assert_eq!(
        SmsgGossipMessage::decode_body(&empty).unwrap(),
        empty_expected
    );
    assert_eq!(empty_expected.encoded_body_len().unwrap(), 24);
    assert_eq!(empty_expected.encode_body().unwrap(), empty);

    let mut impossible_count = empty;
    impossible_count[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgGossipMessage::decode_body(&impossible_count),
        Err(GossipError::CountInfeasible { .. })
    ));
}

#[test]
fn npc_text_language_u32_native_regression_and_fixed_records() {
    let bytes = fixture(include_str!("fixtures/spec_041/npc-text-update-eight.hex"));
    let expected = npc_text_fixture_value();
    assert_eq!(SmsgNpcTextUpdate::OPCODE, 0x0180);
    assert_eq!(SmsgNpcTextUpdate::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgNpcTextUpdate::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgNpcTextUpdate::decode_body(&trailing),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn gossip_poi_literal_preserves_flags_and_asymmetric_coordinates() {
    let bytes = fixture(include_str!("fixtures/spec_041/gossip-poi-asymmetric.hex"));
    let expected = SmsgGossipPoi {
        flags: 0xAABB_CCDD,
        position: Vector2::new([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0xC020_0000),
        ]),
        icon: 7,
        data: 0x1020_3040,
        location_name: wire_string(b"Inn"),
    };
    assert_eq!(SmsgGossipPoi::OPCODE, 0x0224);
    assert_eq!(SmsgGossipPoi::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGossipPoi::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgGossipPoi::decode_body(&trailing),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_gossip_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..512)) {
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

        if let Ok(message) = CmsgGossipSelectOption::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgGossipMessage::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgNpcTextUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgGossipPoi::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
