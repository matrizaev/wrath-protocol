//! SPEC-041 native-backed gossip-open and gossip-close body tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, Vector2, WireCString};
use wrath_protocol::world::messages::death::SmsgPlayerBindError;
use wrath_protocol::world::messages::gossip::{
    CmsgGossipHello, CmsgGossipSelectOption, GossipError, GossipMenuEntry, GossipQuestEntry,
    NpcTextEmote, NpcTextRecord, SmsgGossipComplete, SmsgGossipMessage, SmsgGossipPoi,
    SmsgNpcTextUpdate,
};
use wrath_protocol::world::opcode::{
    CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection, ServerOpcode,
    opcode_info, resolve_server_opcode,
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
fn gossip_non_codec_rows_remain_unimplemented_in_runtime() {
    let opcode = 0x0181_u16;
    let info = opcode_info(u32::from(opcode)).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Server(raw),
            direction: PacketDirection::ServerToClient,
            ..
        }) if raw.value() == opcode
    ));
}

#[test]
fn player_bind_error_has_valid_empty_server_body() {
    let body = fixture(include_str!(
        "fixtures/spec_041/player-bind-error-empty.hex"
    ));
    let info = resolve_server_opcode(ServerOpcode::new(SmsgPlayerBindError::OPCODE)).unwrap();

    assert_eq!(SmsgPlayerBindError::OPCODE, 0x01B6);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        SmsgPlayerBindError::decode_body(&body).unwrap(),
        SmsgPlayerBindError
    );
    assert_eq!(SmsgPlayerBindError.encoded_body_len(), body.len());
    assert_eq!(SmsgPlayerBindError.encode_body().unwrap(), body);
    assert!(SmsgPlayerBindError::decode_body(&[0]).is_err());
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

#[expect(
    clippy::unwrap_used,
    reason = "test fixture strings are authored without interior NUL bytes"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

fn empty_gossip_option() -> GossipMenuEntry {
    GossipMenuEntry {
        id: 0xAABB_CCDD,
        item_icon: 7,
        coded: 0x81,
        money_required: 0x0102_0304,
        message: wire_string(b""),
        accept_text: wire_string(b""),
    }
}

fn gossip_message_with_options(count: usize) -> SmsgGossipMessage {
    SmsgGossipMessage {
        guid: Guid::new(0x0102_0304_0506_0708),
        menu_id: 0x1122_3344,
        title_text_id: 0x5566_7788,
        gossips: vec![empty_gossip_option(); count],
        quests: Vec::new(),
    }
}

fn empty_gossip_quest() -> GossipQuestEntry {
    GossipQuestEntry {
        quest_id: 1,
        quest_icon: 2,
        level: 3,
        flags: 4,
        repeatable: 0x80,
        title: wire_string(b""),
    }
}

fn gossip_message_with_quests(count: usize) -> SmsgGossipMessage {
    SmsgGossipMessage {
        guid: Guid::default(),
        menu_id: 0,
        title_text_id: 0,
        gossips: Vec::new(),
        quests: vec![empty_gossip_quest(); count],
    }
}

fn gossip_message_with_quest_title(title: WireCString) -> SmsgGossipMessage {
    SmsgGossipMessage {
        guid: Guid::default(),
        menu_id: 0,
        title_text_id: 0,
        gossips: Vec::new(),
        quests: vec![GossipQuestEntry {
            quest_id: 0,
            quest_icon: 0,
            level: 0,
            flags: 0,
            repeatable: 0,
            title,
        }],
    }
}

fn append_c_string(body: &mut Vec<u8>, value: &[u8]) {
    body.extend_from_slice(value);
    body.push(0);
}

fn gossip_body_with_option_strings(message: &[u8], accept_text: &[u8]) -> Vec<u8> {
    let mut body = vec![0; 16];
    body.extend_from_slice(&1_u32.to_le_bytes());
    body.extend_from_slice(&[0; 10]);
    append_c_string(&mut body, message);
    append_c_string(&mut body, accept_text);
    body.extend_from_slice(&0_u32.to_le_bytes());
    body
}

fn gossip_body_with_quest_title(title: &[u8]) -> Vec<u8> {
    let mut body = vec![0; 20];
    body.extend_from_slice(&1_u32.to_le_bytes());
    body.extend_from_slice(&[0; 17]);
    append_c_string(&mut body, title);
    body
}

fn gossip_body_with_quests(count: u32) -> Vec<u8> {
    let mut body = vec![0; 20];
    body.extend_from_slice(&count.to_le_bytes());
    for _ in 0..count {
        body.extend_from_slice(&1_u32.to_le_bytes());
        body.extend_from_slice(&2_u32.to_le_bytes());
        body.extend_from_slice(&3_u32.to_le_bytes());
        body.extend_from_slice(&4_u32.to_le_bytes());
        body.push(0x80);
        body.push(0);
    }
    body
}

fn npc_text_body_with_first_strings(first: &[u8], second: &[u8]) -> Vec<u8> {
    let mut body = vec![0; 4];
    for index in 0..8 {
        body.extend_from_slice(&[0; 4]);
        if index == 0 {
            append_c_string(&mut body, first);
            append_c_string(&mut body, second);
        } else {
            body.extend_from_slice(&[0; 2]);
        }
        body.extend_from_slice(&[0; 28]);
    }
    body
}

fn npc_text_message_with_first_strings(first: &[u8], second: &[u8]) -> SmsgNpcTextUpdate {
    let empty_record = NpcTextRecord {
        probability: F32Bits::from_bits(0),
        texts: [wire_string(b""), wire_string(b"")],
        language: 0,
        emotes: [NpcTextEmote { delay: 0, emote: 0 }; 3],
    };
    let texts = std::array::from_fn(|index| {
        if index == 0 {
            NpcTextRecord {
                probability: F32Bits::from_bits(0),
                texts: [wire_string(first), wire_string(second)],
                language: 0,
                emotes: [NpcTextEmote { delay: 0, emote: 0 }; 3],
            }
        } else {
            empty_record.clone()
        }
    });
    SmsgNpcTextUpdate { text_id: 0, texts }
}

fn poi_body_with_name(name: &[u8]) -> Vec<u8> {
    let mut body = vec![0; 20];
    append_c_string(&mut body, name);
    body
}

fn empty_poi_with_name(name: WireCString) -> SmsgGossipPoi {
    SmsgGossipPoi {
        flags: 0,
        position: Vector2::new([F32Bits::from_bits(0), F32Bits::from_bits(0)]),
        icon: 0,
        data: 0,
        location_name: name,
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture construction always supplies exactly eight records"
)]
fn npc_text_fixture_value() -> SmsgNpcTextUpdate {
    let mut texts = Vec::new();
    for index in 0..8 {
        let (first, second) = match index {
            0 => (b"A".as_slice(), b"B".as_slice()),
            7 => (b"Last".as_slice(), b"Record".as_slice()),
            _ => (b"".as_slice(), b"".as_slice()),
        };
        let emotes = match index {
            0 => [
                NpcTextEmote { delay: 1, emote: 2 },
                NpcTextEmote { delay: 3, emote: 4 },
                NpcTextEmote { delay: 5, emote: 6 },
            ],
            7 => [
                NpcTextEmote {
                    delay: 0x1020_3040,
                    emote: 0x5060_7080,
                },
                NpcTextEmote {
                    delay: 0x90A0_B0C0,
                    emote: 0xD0E0_F001,
                },
                NpcTextEmote {
                    delay: 0x1122_3344,
                    emote: 0x5566_7788,
                },
            ],
            _ => [NpcTextEmote { delay: 0, emote: 0 }; 3],
        };
        texts.push(NpcTextRecord {
            probability: F32Bits::from_bits(match index {
                0 => 0x3F00_0000,
                7 => 0xC248_0000,
                _ => 0,
            }),
            texts: [wire_string(first), wire_string(second)],
            language: match index {
                0 => 0x1122_3344,
                7 => 0xA1B2_C3D4,
                _ => 0,
            },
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
    let client_opcode: u32 = CmsgGossipSelectOption::OPCODE;
    assert_eq!(client_opcode, 0x017C);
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

    let empty_code = fixture(include_str!(
        "fixtures/spec_041/gossip-select-option-empty-code.hex"
    ));
    let empty_code_expected = CmsgGossipSelectOption {
        code: Some(wire_string(b"")),
        ..expected
    };
    assert_eq!(
        CmsgGossipSelectOption::decode_body(&empty_code).unwrap(),
        empty_code_expected
    );
    assert_eq!(
        empty_code_expected.encoded_body_len().unwrap(),
        empty_code.len()
    );
    assert_eq!(empty_code_expected.encode_body().unwrap(), empty_code);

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
fn gossip_message_literal_preserves_raw_flags_and_quest_level() {
    let bytes = fixture(include_str!("fixtures/spec_041/gossip-message-mixed.hex"));
    let expected = SmsgGossipMessage {
        guid: Guid::new(0x0102_0304_0506_0708),
        menu_id: 0x1122_3344,
        title_text_id: 0x5566_7788,
        gossips: vec![
            GossipMenuEntry {
                id: 0xAABB_CCDD,
                item_icon: 7,
                coded: 0x81,
                money_required: 0x0102_0304,
                message: wire_string(b"Talk"),
                accept_text: wire_string(b"Pay"),
            },
            GossipMenuEntry {
                id: 9,
                item_icon: 2,
                coded: 0x02,
                money_required: 0,
                message: wire_string(b"X"),
                accept_text: wire_string(b""),
            },
        ],
        quests: vec![GossipQuestEntry {
            quest_id: 0x1122,
            quest_icon: 3,
            level: 0xA1B2_C3D4,
            flags: 0xAABB_CCDD,
            repeatable: 0x80,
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
    for end in 0..empty.len() {
        assert!(SmsgGossipMessage::decode_body(&empty[..end]).is_err());
    }

    let mut infeasible_count = empty.clone();
    infeasible_count[16..20].copy_from_slice(&1_u32.to_le_bytes());
    assert!(matches!(
        SmsgGossipMessage::decode_body(&infeasible_count),
        Err(GossipError::CountInfeasible {
            field: "gossip options",
            ..
        })
    ));

    let mut over_limit_count = empty;
    over_limit_count[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgGossipMessage::decode_body(&over_limit_count),
        Err(GossipError::CountInfeasible {
            field: "gossip options",
            ..
        })
    ));

    let mut impossible_quest_count =
        fixture(include_str!("fixtures/spec_041/gossip-message-empty.hex"));
    impossible_quest_count[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgGossipMessage::decode_body(&impossible_quest_count),
        Err(GossipError::CountTooLarge {
            field: "gossip quests",
            maximum: 32,
            ..
        })
    ));
}

#[test]
fn gossip_message_clamps_declared_count_to_native_32_option_cursor() {
    let max_bytes = fixture(include_str!(
        "fixtures/spec_041/gossip-message-options-32.hex"
    ));
    let max_expected = gossip_message_with_options(32);
    assert_eq!(max_bytes.len(), 408);
    assert_eq!(
        SmsgGossipMessage::decode_body(&max_bytes).unwrap(),
        max_expected
    );
    assert_eq!(max_expected.encoded_body_len().unwrap(), max_bytes.len());
    assert_eq!(max_expected.encode_body().unwrap(), max_bytes);
    for end in 0..max_bytes.len() {
        assert!(SmsgGossipMessage::decode_body(&max_bytes[..end]).is_err());
    }
    let mut max_trailing = max_bytes;
    max_trailing.push(0xEE);
    assert!(matches!(
        SmsgGossipMessage::decode_body(&max_trailing),
        Err(GossipError::Read(ReadError::TrailingBytes { .. }))
    ));

    let clamped_bytes = fixture(include_str!(
        "fixtures/spec_041/gossip-message-options-33.hex"
    ));
    assert_eq!(clamped_bytes.len(), 408);
    assert_eq!(
        SmsgGossipMessage::decode_body(&clamped_bytes).unwrap(),
        max_expected
    );
    for end in 0..clamped_bytes.len() {
        assert!(SmsgGossipMessage::decode_body(&clamped_bytes[..end]).is_err());
    }
    let mut canonical_bytes = clamped_bytes.clone();
    canonical_bytes[16..20].copy_from_slice(&32_u32.to_le_bytes());
    assert_eq!(max_expected.encode_body().unwrap(), canonical_bytes);
    assert_ne!(canonical_bytes, clamped_bytes);

    let mut maximum_declared_count = clamped_bytes;
    maximum_declared_count[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        SmsgGossipMessage::decode_body(&maximum_declared_count).unwrap(),
        max_expected
    );

    let over_limit_message = gossip_message_with_options(33);
    assert!(matches!(
        over_limit_message.encoded_body_len(),
        Err(GossipError::CountTooLarge {
            field: "gossip options",
            count: 33,
            maximum: 32,
        })
    ));
    assert!(matches!(
        over_limit_message.encode_body(),
        Err(GossipError::CountTooLarge {
            field: "gossip options",
            count: 33,
            maximum: 32,
        })
    ));
}

#[test]
fn gossip_message_rejects_quest_count_above_native_32_entry_storage() {
    let maximum_body = gossip_body_with_quests(32);
    let maximum_message = gossip_message_with_quests(32);
    assert_eq!(maximum_body.len(), 600);
    assert_eq!(
        SmsgGossipMessage::decode_body(&maximum_body).unwrap(),
        maximum_message
    );
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_body.len()
    );
    assert_eq!(maximum_message.encode_body().unwrap(), maximum_body);

    let over_limit_body = gossip_body_with_quests(33);
    assert_eq!(over_limit_body.len(), 618);
    assert!(matches!(
        SmsgGossipMessage::decode_body(&over_limit_body),
        Err(GossipError::CountTooLarge {
            field: "gossip quests",
            count: 33,
            maximum: 32,
        })
    ));

    let over_limit_message = gossip_message_with_quests(33);
    assert!(matches!(
        over_limit_message.encoded_body_len(),
        Err(GossipError::CountTooLarge {
            field: "gossip quests",
            count: 33,
            maximum: 32,
        })
    ));
    assert!(matches!(
        over_limit_message.encode_body(),
        Err(GossipError::CountTooLarge {
            field: "gossip quests",
            count: 33,
            maximum: 32,
        })
    ));
}

#[test]
fn gossip_option_c_string_capacity_boundaries() {
    for (field, message_slot) in [
        ("gossip option message", true),
        ("gossip option accept text", false),
    ] {
        let maximum_text = vec![b'x'; 2047];
        let (message_text, accept_text) = if message_slot {
            (maximum_text, Vec::new())
        } else {
            (Vec::new(), maximum_text)
        };
        let expected = SmsgGossipMessage {
            guid: Guid::default(),
            menu_id: 0,
            title_text_id: 0,
            gossips: vec![GossipMenuEntry {
                id: 0,
                item_icon: 0,
                coded: 0,
                money_required: 0,
                message: wire_string(&message_text),
                accept_text: wire_string(&accept_text),
            }],
            quests: Vec::new(),
        };
        let body = gossip_body_with_option_strings(&message_text, &accept_text);
        assert_eq!(SmsgGossipMessage::decode_body(&body).unwrap(), expected);
        assert_eq!(expected.encoded_body_len().unwrap(), body.len());
        assert_eq!(expected.encode_body().unwrap(), body);

        let overlong_text = vec![b'x'; 2048];
        let (message_text, accept_text) = if message_slot {
            (overlong_text, Vec::new())
        } else {
            (Vec::new(), overlong_text)
        };
        let overlong_body = gossip_body_with_option_strings(&message_text, &accept_text);
        assert!(matches!(
            SmsgGossipMessage::decode_body(&overlong_body),
            Err(GossipError::Read(ReadError::MissingTerminator { .. }))
        ));
        let overlong_message = SmsgGossipMessage {
            guid: Guid::default(),
            menu_id: 0,
            title_text_id: 0,
            gossips: vec![GossipMenuEntry {
                id: 0,
                item_icon: 0,
                coded: 0,
                money_required: 0,
                message: wire_string(&message_text),
                accept_text: wire_string(&accept_text),
            }],
            quests: Vec::new(),
        };
        assert!(matches!(
            overlong_message.encoded_body_len(),
            Err(GossipError::StringTooLong {
                field: actual_field,
                length: 2048,
                maximum: 2047,
            }) if actual_field == field
        ));
        assert!(matches!(
            overlong_message.encode_body(),
            Err(GossipError::StringTooLong {
                field: actual_field,
                length: 2048,
                maximum: 2047,
            }) if actual_field == field
        ));
    }
}

#[test]
fn gossip_quest_title_c_string_capacity_boundaries() {
    let maximum_title = vec![b'q'; 511];
    let maximum_quest_message = gossip_message_with_quest_title(wire_string(&maximum_title));
    let maximum_title_body = gossip_body_with_quest_title(&maximum_title);
    assert_eq!(
        SmsgGossipMessage::decode_body(&maximum_title_body).unwrap(),
        maximum_quest_message
    );
    assert_eq!(
        maximum_quest_message.encoded_body_len().unwrap(),
        maximum_title_body.len()
    );
    assert_eq!(
        maximum_quest_message.encode_body().unwrap(),
        maximum_title_body
    );

    let overlong_title = vec![b'q'; 512];
    let overlong_title_body = gossip_body_with_quest_title(&overlong_title);
    assert!(matches!(
        SmsgGossipMessage::decode_body(&overlong_title_body),
        Err(GossipError::Read(ReadError::MissingTerminator { .. }))
    ));
    let overlong_quest_message = gossip_message_with_quest_title(wire_string(&overlong_title));
    assert!(matches!(
        overlong_quest_message.encoded_body_len(),
        Err(GossipError::StringTooLong {
            field: "gossip quest title",
            length: 512,
            maximum: 511,
        })
    ));
    assert!(matches!(
        overlong_quest_message.encode_body(),
        Err(GossipError::StringTooLong {
            field: "gossip quest title",
            length: 512,
            maximum: 511,
        })
    ));
}

#[test]
fn npc_text_c_string_capacity_boundaries() {
    for second_alternative in [false, true] {
        let maximum_text = vec![b'n'; 2999];
        let (first, second) = if second_alternative {
            (Vec::new(), maximum_text)
        } else {
            (maximum_text, Vec::new())
        };
        let expected = npc_text_message_with_first_strings(&first, &second);
        let body = npc_text_body_with_first_strings(&first, &second);
        assert_eq!(SmsgNpcTextUpdate::decode_body(&body).unwrap(), expected);
        assert_eq!(expected.encoded_body_len().unwrap(), body.len());
        assert_eq!(expected.encode_body().unwrap(), body);

        let overlong_text = vec![b'n'; 3000];
        let (first, second) = if second_alternative {
            (Vec::new(), overlong_text)
        } else {
            (overlong_text, Vec::new())
        };
        let overlong_body = npc_text_body_with_first_strings(&first, &second);
        assert!(matches!(
            SmsgNpcTextUpdate::decode_body(&overlong_body),
            Err(GossipError::Read(ReadError::MissingTerminator { .. }))
        ));
        let overlong_message = npc_text_message_with_first_strings(&first, &second);
        assert!(matches!(
            overlong_message.encoded_body_len(),
            Err(GossipError::StringTooLong {
                field: "NPC text alternative",
                length: 3000,
                maximum: 2999,
            })
        ));
        assert!(matches!(
            overlong_message.encode_body(),
            Err(GossipError::StringTooLong {
                field: "NPC text alternative",
                length: 3000,
                maximum: 2999,
            })
        ));
    }
}

#[test]
fn gossip_poi_c_string_capacity_boundaries() {
    let maximum_name = vec![b'p'; 63];
    let maximum_poi = empty_poi_with_name(wire_string(&maximum_name));
    let maximum_poi_body = poi_body_with_name(&maximum_name);
    assert_eq!(
        SmsgGossipPoi::decode_body(&maximum_poi_body).unwrap(),
        maximum_poi
    );
    assert_eq!(
        maximum_poi.encoded_body_len().unwrap(),
        maximum_poi_body.len()
    );
    assert_eq!(maximum_poi.encode_body().unwrap(), maximum_poi_body);

    let overlong_name = vec![b'p'; 64];
    let overlong_poi_body = poi_body_with_name(&overlong_name);
    assert!(matches!(
        SmsgGossipPoi::decode_body(&overlong_poi_body),
        Err(GossipError::Read(ReadError::MissingTerminator { .. }))
    ));
    let overlong_poi = empty_poi_with_name(wire_string(&overlong_name));
    assert!(matches!(
        overlong_poi.encoded_body_len(),
        Err(GossipError::StringTooLong {
            field: "gossip POI location name",
            length: 64,
            maximum: 63,
        })
    ));
    assert!(matches!(
        overlong_poi.encode_body(),
        Err(GossipError::StringTooLong {
            field: "gossip POI location name",
            length: 64,
            maximum: 63,
        })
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

        match SmsgPlayerBindError::decode_body(&bytes) {
            Ok(message) => {
                prop_assert!(bytes.is_empty());
                prop_assert_eq!(message.encoded_body_len(), 0);
                let encoded = message.encode_body().unwrap();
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
            let declared_count = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
            if declared_count > 32 {
                prop_assert_eq!(message.gossips.len(), 32);
                let mut canonical = bytes.clone();
                canonical[16..20].copy_from_slice(&32_u32.to_le_bytes());
                prop_assert_eq!(encoded.as_slice(), canonical.as_slice());
            } else {
                prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            }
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
