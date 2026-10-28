//! SPEC-064 diagnostic catalog and `SMSG_CHECK_FOR_BOTS` codec regressions.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::diagnostic::{DiagnosticError, SmsgCheckForBots};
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
        let expected_status = if opcode == SmsgCheckForBots::OPCODE {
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
                assert!(matches!(
                    resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                    Err(OpcodeError::KnownUnimplemented {
                        opcode: OpcodeValue::Client(raw),
                        canonical_name,
                        direction: PacketDirection::ClientToServer,
                    }) if raw.value() == u32::from(opcode) && canonical_name == name
                ));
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
                if opcode == SmsgCheckForBots::OPCODE {
                    assert_eq!(
                        resolve_server_opcode(ServerOpcode::new(opcode))
                            .expect("SPEC-064 admits this native server-to-client codec"),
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
}
