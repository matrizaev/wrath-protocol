//! SPEC-064 diagnostic catalog and source-evidenced body codec regressions.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::diagnostic::{
    CmsgBotDetected, CmsgBotDetected2, DiagnosticError, SmsgCheckForBots, SmsgCooldownCheat,
    SmsgTestDropRateResult,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

const DIAGNOSTIC_ROWS: [(u16, &str, PacketDirection); 74] = [
    (
        0x000C,
        "CMSG_DEBUG_CHANGECELLZONE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0015,
        "SMSG_CHECK_FOR_BOTS",
        PacketDirection::ServerToClient,
    ),
    (
        0x0017,
        "CMSG_BOT_DETECTED2",
        PacketDirection::ClientToServer,
    ),
    (
        0x001F,
        "CMSG_WEATHER_SPEED_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0024,
        "CMSG_CHEAT_SETMONEY",
        PacketDirection::ClientToServer,
    ),
    (0x0025, "CMSG_LEVEL_CHEAT", PacketDirection::ClientToServer),
    (
        0x0026,
        "CMSG_PET_LEVEL_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0028,
        "CMSG_COOLDOWN_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0029,
        "CMSG_USE_SKILL_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x002E,
        "CMSG_DEBUG_AISTATE",
        PacketDirection::ClientToServer,
    ),
    (
        0x002F,
        "SMSG_DEBUG_AISTATE",
        PacketDirection::ServerToClient,
    ),
    (
        0x0030,
        "CMSG_DISABLE_PVP_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x00F8,
        "CMSG_TRIGGER_CINEMATIC_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0126,
        "CMSG_SET_FACTION_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0140,
        "CMSG_DEBUG_PASSIVE_AURA",
        PacketDirection::ClientToServer,
    ),
    (
        0x01D8,
        "CMSG_SET_SKILL_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x01E1,
        "SMSG_COOLDOWN_CHEAT",
        PacketDirection::ServerToClient,
    ),
    (
        0x021D,
        "CMSG_SET_STAT_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (0x0221, "CMSG_XP_CHEAT", PacketDirection::ClientToServer),
    (
        0x0223,
        "CMSG_CHARACTER_POINT_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0227,
        "CMSG_SERVER_COMMAND",
        PacketDirection::ClientToServer,
    ),
    (
        0x024D,
        "SMSG_DEBUGAURAPROC",
        PacketDirection::ServerToClient,
    ),
    (
        0x026C,
        "CMSG_PLAYER_AI_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0281,
        "CMSG_RESET_FACTION_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0287,
        "CMSG_SET_DURABILITY_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0288,
        "CMSG_SET_PVP_RANK_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0289,
        "CMSG_ADD_PVP_MEDAL_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x028A,
        "CMSG_DEL_PVP_MEDAL_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0294,
        "CMSG_TEST_DROP_RATE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0295,
        "SMSG_TEST_DROP_RATE_RESULT",
        PacketDirection::ServerToClient,
    ),
    (
        0x02B2,
        "CMSG_SERVER_BROADCAST",
        PacketDirection::ClientToServer,
    ),
    (0x02B5, "CMSG_RUN_SCRIPT", PacketDirection::ClientToServer),
    (
        0x02B6,
        "SMSG_SCRIPT_MESSAGE",
        PacketDirection::ServerToClient,
    ),
    (
        0x0315,
        "CMSG_DEBUG_ACTIONS_START",
        PacketDirection::ClientToServer,
    ),
    (
        0x0316,
        "CMSG_DEBUG_ACTIONS_STOP",
        PacketDirection::ClientToServer,
    ),
    (0x0323, "CMSG_LUA_USAGE", PacketDirection::ClientToServer),
    (
        0x032C,
        "CMSG_IGNORE_KNOCKBACK_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x037B,
        "CMSG_CHEAT_SET_HONOR_CURRENCY",
        PacketDirection::ClientToServer,
    ),
    (
        0x037C,
        "CMSG_CHEAT_SET_ARENA_CURRENCY",
        PacketDirection::ClientToServer,
    ),
    (
        0x0387,
        "CMSG_MAELSTROM_INVALIDATE_CACHE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0395,
        "CMSG_MAELSTROM_GM_SENT_MAIL",
        PacketDirection::ClientToServer,
    ),
    (
        0x0399,
        "CMSG_ACTIVE_PVP_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x039A,
        "CMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY",
        PacketDirection::ClientToServer,
    ),
    (
        0x039B,
        "SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE",
        PacketDirection::ServerToClient,
    ),
    (
        0x039C,
        "SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE",
        PacketDirection::ServerToClient,
    ),
    (
        0x03A8,
        "CMSG_IGNORE_REQUIREMENTS_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x03A9,
        "SMSG_IGNORE_REQUIREMENTS_CHEAT",
        PacketDirection::ServerToClient,
    ),
    (0x03C0, "CMSG_BOT_DETECTED", PacketDirection::ClientToServer),
    (
        0x03C2,
        "CMSG_CHEAT_PLAYER_LOGIN",
        PacketDirection::ClientToServer,
    ),
    (
        0x03C3,
        "CMSG_CHEAT_PLAYER_LOOKUP",
        PacketDirection::ClientToServer,
    ),
    (
        0x03C4,
        "SMSG_CHEAT_PLAYER_LOOKUP",
        PacketDirection::ServerToClient,
    ),
    (
        0x03D8,
        "CMSG_DEBUG_LIST_TARGETS",
        PacketDirection::ClientToServer,
    ),
    (
        0x03D9,
        "SMSG_DEBUG_LIST_TARGETS",
        PacketDirection::ServerToClient,
    ),
    (
        0x0400,
        "CMSG_MAELSTROM_RENAME_GUILD",
        PacketDirection::ClientToServer,
    ),
    (
        0x0405,
        "CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0406,
        "SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT",
        PacketDirection::ServerToClient,
    ),
    (
        0x041B,
        "CMSG_QUERY_SERVER_BUCK_DATA",
        PacketDirection::ClientToServer,
    ),
    (
        0x041C,
        "CMSG_CLEAR_SERVER_BUCK_DATA",
        PacketDirection::ClientToServer,
    ),
    (
        0x041D,
        "SMSG_SERVER_BUCK_DATA",
        PacketDirection::ServerToClient,
    ),
    (
        0x046E,
        "CMSG_COMPLETE_ACHIEVEMENT_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0470,
        "CMSG_SET_CRITERIA_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x0472,
        "CMSG_UNITANIMTIER_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x047E,
        "CMSG_FORCE_SAY_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (0x048B, "CMSG_DUMP_OBJECTS", PacketDirection::ClientToServer),
    (
        0x048C,
        "SMSG_DUMP_OBJECTS_DATA",
        PacketDirection::ServerToClient,
    ),
    (
        0x0497,
        "CMSG_FLOOD_GRACE_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x04A3,
        "SMSG_SERVER_BUCK_DATA_START",
        PacketDirection::ServerToClient,
    ),
    (
        0x04C9,
        "CMSG_PROFILEDATA_REQUEST",
        PacketDirection::ClientToServer,
    ),
    (
        0x04CA,
        "SMSG_PROFILEDATA_RESPONSE",
        PacketDirection::ServerToClient,
    ),
    (
        0x04CB,
        "CMSG_START_BATTLEFIELD_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x04CC,
        "CMSG_END_BATTLEFIELD_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x04DD,
        "CMSG_SET_PAID_SERVICE_CHEAT",
        PacketDirection::ClientToServer,
    ),
    (
        0x04FB,
        "CMSG_DEBUG_SERVER_GEO",
        PacketDirection::ClientToServer,
    ),
    (
        0x04FC,
        "SMSG_DEBUG_SERVER_GEO",
        PacketDirection::ServerToClient,
    ),
];

#[test]
fn diagnostic_rows_keep_catalog_metadata_and_directional_codec_status() {
    for (opcode, name, direction) in DIAGNOSTIC_ROWS {
        let info = opcode_info(u32::from(opcode))
            .expect("each SPEC-064 row remains present in the public opcode catalog");
        assert_eq!(info.opcode(), opcode, "slot {opcode:#06X}");
        assert_eq!(info.canonical_name(), name, "slot {opcode:#06X}");
        let implemented = opcode == SmsgCheckForBots::OPCODE
            || opcode == SmsgCooldownCheat::OPCODE
            || opcode == SmsgTestDropRateResult::OPCODE
            || opcode == 0x039B
            || u32::from(opcode) == CmsgBotDetected2::OPCODE
            || u32::from(opcode) == CmsgBotDetected::OPCODE;
        let expected_status = if implemented {
            CodecStatus::Implemented
        } else {
            CodecStatus::Unimplemented
        };
        assert_eq!(info.codec_status(), expected_status, "{name}");

        match direction {
            PacketDirection::ClientToServer => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::Catalogued,
                    "client direction for {name}"
                );
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::NotIndicated,
                    "server direction for {name}"
                );
                if implemented {
                    assert_eq!(
                        resolve_client_opcode(ClientOpcode::new(u32::from(opcode)))
                            .expect("source-evidenced client body is implemented"),
                        info
                    );
                } else {
                    assert!(matches!(
                        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                        Err(OpcodeError::KnownUnimplemented {
                            opcode: OpcodeValue::Client(raw),
                            canonical_name,
                            direction: PacketDirection::ClientToServer,
                        }) if raw.value() == u32::from(opcode) && canonical_name == name
                    ));
                }
                assert!(matches!(
                    resolve_server_opcode(ServerOpcode::new(opcode)),
                    Err(OpcodeError::WrongDirection {
                        direction: PacketDirection::ServerToClient,
                        ..
                    })
                ));
            }
            PacketDirection::ServerToClient => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::NotIndicated,
                    "client direction for {name}"
                );
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued,
                    "server direction for {name}"
                );
                if implemented {
                    assert_eq!(
                        resolve_server_opcode(ServerOpcode::new(opcode))
                            .expect("source-evidenced server body is implemented"),
                        info
                    );
                } else {
                    assert!(matches!(
                        resolve_server_opcode(ServerOpcode::new(opcode)),
                        Err(OpcodeError::KnownUnimplemented {
                            opcode: OpcodeValue::Server(raw),
                            canonical_name,
                            direction: PacketDirection::ServerToClient,
                        }) if raw.value() == opcode && canonical_name == name
                    ));
                }
                assert!(matches!(
                    resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                    Err(OpcodeError::WrongDirection {
                        direction: PacketDirection::ClientToServer,
                        ..
                    })
                ));
            }
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-064 fixture contains valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn cmsg_bot_detected2_matches_native_sender_words() {
    let body = fixture(include_str!(
        "fixtures/spec_064/cmsg-bot-detected2-two-u32.hex"
    ));
    assert_eq!(body.len(), 8);
    assert_eq!(CmsgBotDetected2::OPCODE, 0x0017);

    let expected = CmsgBotDetected2 {
        first_word: 0x1234_5678,
        second_word: 0x2BD7_6673,
    };
    let decoded =
        CmsgBotDetected2::decode_body(&body).expect("independent two-word body fixture decodes");
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), 8);
    assert_eq!(expected.encode_body().expect("two raw words encode"), body);
}

#[test]
fn cmsg_bot_detected_matches_native_sender_fields() {
    let body = fixture(include_str!(
        "fixtures/spec_064/cmsg-bot-detected-three-bytes-digest.hex"
    ));
    assert_eq!(body.len(), 23);
    assert_eq!(CmsgBotDetected::OPCODE, 0x03C0);

    let (check_bytes, digest) = body.split_at(3);
    let expected = CmsgBotDetected {
        check_bytes: check_bytes
            .try_into()
            .expect("fixture has three leading sender bytes"),
        digest: digest
            .try_into()
            .expect("fixture has twenty trailing raw bytes"),
    };
    let decoded =
        CmsgBotDetected::decode_body(&body).expect("independent 23-byte body fixture decodes");
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), 23);
    assert_eq!(expected.encode_body().expect("raw fields encode"), body);
}

#[test]
fn source_evidenced_client_diagnostics_reject_local_prefix_and_suffix_errors() {
    let two_words = fixture(include_str!(
        "fixtures/spec_064/cmsg-bot-detected2-two-u32.hex"
    ));
    for prefix_length in 0..two_words.len() {
        assert!(matches!(
            CmsgBotDetected2::decode_body(&two_words[..prefix_length]),
            Err(DiagnosticError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut two_words_with_suffix = two_words;
    two_words_with_suffix.push(0);
    assert!(matches!(
        CmsgBotDetected2::decode_body(&two_words_with_suffix),
        Err(DiagnosticError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1,
        }))
    ));

    let raw_fields = fixture(include_str!(
        "fixtures/spec_064/cmsg-bot-detected-three-bytes-digest.hex"
    ));
    for prefix_length in 0..raw_fields.len() {
        assert!(matches!(
            CmsgBotDetected::decode_body(&raw_fields[..prefix_length]),
            Err(DiagnosticError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut raw_fields_with_suffix = raw_fields;
    raw_fields_with_suffix.push(0);
    assert!(matches!(
        CmsgBotDetected::decode_body(&raw_fields_with_suffix),
        Err(DiagnosticError::Read(ReadError::TrailingBytes {
            offset: 23,
            remaining: 1,
        }))
    ));
}

#[test]
fn smsg_cooldown_cheat_matches_native_full_guid_fixture() {
    let body = fixture(include_str!(
        "fixtures/spec_064/smsg-cooldown-cheat-guid.hex"
    ));
    let expected = SmsgCooldownCheat {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let decoded =
        SmsgCooldownCheat::decode_body(&body).expect("native full-GUID body fixture decodes");

    assert_eq!(SmsgCooldownCheat::OPCODE, 0x01E1);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), 8);
    assert_eq!(decoded.encode_body().expect("full GUID encodes"), body);
}

#[test]
fn smsg_test_drop_rate_result_matches_native_bounded_raw_cstring() {
    let body = fixture(include_str!(
        "fixtures/spec_064/smsg-test-drop-rate-result-cstring.hex"
    ));
    let expected = SmsgTestDropRateResult::try_new(
        WireCString::try_from_bytes(b"native drop rate").expect("fixture string is valid"),
    )
    .expect("native destination capacity admits fixture string");
    let decoded = SmsgTestDropRateResult::decode_body(&body)
        .expect("native bounded C-string body fixture decodes");

    assert_eq!(SmsgTestDropRateResult::OPCODE, 0x0295);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.text().as_bytes(), b"native drop rate");
    assert_eq!(
        decoded.encoded_body_len().expect("bounded string length"),
        body.len()
    );
    assert_eq!(decoded.encode_body().expect("raw C string encodes"), body);

    for prefix_length in 0..body.len() {
        assert!(matches!(
            SmsgTestDropRateResult::decode_body(&body[..prefix_length]),
            Err(DiagnosticError::Primitive(_))
        ));
    }
    let mut with_suffix = body.clone();
    with_suffix.push(0x4D);
    assert!(matches!(
        SmsgTestDropRateResult::decode_body(&with_suffix),
        Err(DiagnosticError::Read(ReadError::TrailingBytes {
            offset,
            remaining: 1,
        })) if offset == body.len()
    ));

    let too_long = vec![b'a'; SmsgTestDropRateResult::MAX_TEXT_WIRE_LEN];
    let too_long_text = WireCString::try_from_bytes(&too_long)
        .expect("synthetic over-capacity string has no interior NUL");
    assert!(matches!(
        SmsgTestDropRateResult::try_new(too_long_text),
        Err(DiagnosticError::FieldTooLong {
            actual: 0x401,
            maximum: 0x400,
            ..
        })
    ));
    let mut too_long_body = too_long;
    too_long_body.push(0);
    assert!(matches!(
        SmsgTestDropRateResult::decode_body(&too_long_body),
        Err(DiagnosticError::Primitive(_))
    ));

    let maximum = vec![b'a'; SmsgTestDropRateResult::MAX_TEXT_WIRE_LEN - 1];
    let maximum_text =
        WireCString::try_from_bytes(&maximum).expect("maximum native string has no interior NUL");
    let maximum_message = SmsgTestDropRateResult::try_new(maximum_text)
        .expect("native 0x400-byte destination includes terminator");
    assert_eq!(
        maximum_message
            .encoded_body_len()
            .expect("maximum bounded string length"),
        0x400
    );
}

#[test]
fn smsg_check_for_bots_matches_independent_body_fixture() {
    let body = fixture(include_str!(
        "fixtures/spec_064/smsg-check-for-bots-raw-16.hex"
    ));
    assert_eq!(body.len(), 16, "fixture is the native fixed-width field");
    assert_eq!(SmsgCheckForBots::OPCODE, 0x0015);

    let decoded =
        SmsgCheckForBots::decode_body(&body).expect("the independent 16-byte body fixture decodes");
    assert_eq!(decoded.key.as_slice(), body.as_slice());
    assert_eq!(decoded.encoded_body_len().expect("fixed body length"), 16);

    let key: [u8; 16] = body
        .as_slice()
        .try_into()
        .expect("fixture width matches the public fixed array");
    let constructed = SmsgCheckForBots { key };
    assert_eq!(
        constructed.encode_body().expect("fixed key encodes"),
        body,
        "independently constructed key writes the literal fixture"
    );
}

#[test]
fn smsg_check_for_bots_rejects_every_strict_prefix_and_trailing_data() {
    let body = fixture(include_str!(
        "fixtures/spec_064/smsg-check-for-bots-raw-16.hex"
    ));

    for prefix_length in 0..body.len() {
        assert!(matches!(
            SmsgCheckForBots::decode_body(&body[..prefix_length]),
            Err(DiagnosticError::Read(ReadError::Truncated { .. }))
        ));
    }

    let mut trailing = body;
    trailing.push(0);
    assert!(matches!(
        SmsgCheckForBots::decode_body(&trailing),
        Err(DiagnosticError::Read(ReadError::TrailingBytes {
            offset: 16,
            remaining: 1,
        }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_smsg_check_for_bots_inputs_never_panic(input in prop::collection::vec(any::<u8>(), 0..=64)) {
        if let Ok(message) = SmsgCheckForBots::decode_body(&input) {
            prop_assert_eq!(input.len(), 16);
            prop_assert_eq!(message.key.as_slice(), input.as_slice());
            prop_assert_eq!(message.encoded_body_len().expect("fixed body length"), 16);
            prop_assert_eq!(message.encode_body().expect("decoded key re-encodes"), input);
        }
    }

    #[test]
    fn arbitrary_cmsg_bot_detected2_inputs_never_panic(input in prop::collection::vec(any::<u8>(), 0..=32)) {
        if let Ok(message) = CmsgBotDetected2::decode_body(&input) {
            prop_assert_eq!(input.len(), 8);
            prop_assert_eq!(message.encoded_body_len(), 8);
            prop_assert_eq!(message.encode_body().expect("decoded words re-encode"), input);
        }
    }

    #[test]
    fn arbitrary_cmsg_bot_detected_inputs_never_panic(input in prop::collection::vec(any::<u8>(), 0..=64)) {
        if let Ok(message) = CmsgBotDetected::decode_body(&input) {
            prop_assert_eq!(input.len(), 23);
            prop_assert_eq!(message.encoded_body_len(), 23);
            prop_assert_eq!(message.encode_body().expect("decoded fields re-encode"), input);
        }
    }

    #[test]
    fn arbitrary_smsg_cooldown_cheat_inputs_never_panic(input in prop::collection::vec(any::<u8>(), 0..=32)) {
        if let Ok(message) = SmsgCooldownCheat::decode_body(&input) {
            prop_assert_eq!(input.len(), 8);
            prop_assert_eq!(message.encoded_body_len(), 8);
            prop_assert_eq!(message.encode_body().expect("decoded GUID re-encodes"), input);
        }
    }

    #[test]
    fn arbitrary_smsg_drop_rate_result_inputs_never_panic(input in prop::collection::vec(any::<u8>(), 0..=2048)) {
        if let Ok(message) = SmsgTestDropRateResult::decode_body(&input) {
            prop_assert!(input.len() <= SmsgTestDropRateResult::MAX_TEXT_WIRE_LEN);
            prop_assert_eq!(
                message.encoded_body_len().expect("bounded string length"),
                input.len()
            );
            prop_assert_eq!(message.encode_body().expect("decoded C string re-encodes"), input);
        }
    }
}
