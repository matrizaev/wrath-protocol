//! SPEC-068 dispatch and bounded catalog-review boundary checks.

use wrath_protocol::world::envelope::server_payload::ServerPayloadError;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{DispatchError, decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, PacketDirection, ServerOpcode,
    opcode_catalog, opcode_info,
};

const REVIEWED_CATALOG_ONLY_ROWS: &[(u16, &str, PacketDirection)] = &[
    (0x0003, "SMSG_DBLOOKUP", PacketDirection::ServerToClient),
    (0x000A, "CMSG_ZONE_MAP", PacketDirection::ClientToServer),
    (0x000B, "SMSG_ZONE_MAP", PacketDirection::ServerToClient),
    (0x000F, "CMSG_RECHARGE", PacketDirection::ClientToServer),
    (
        0x0011,
        "CMSG_CREATEMONSTER",
        PacketDirection::ClientToServer,
    ),
    (
        0x0012,
        "CMSG_DESTROYMONSTER",
        PacketDirection::ClientToServer,
    ),
    (
        0x0016,
        "CMSG_MAKEMONSTERATTACKGUID",
        PacketDirection::ClientToServer,
    ),
    (0x0018, "CMSG_FORCEACTION", PacketDirection::ClientToServer),
    (
        0x0019,
        "CMSG_FORCEACTIONONOTHER",
        PacketDirection::ClientToServer,
    ),
    (
        0x001A,
        "CMSG_FORCEACTIONSHOW",
        PacketDirection::ClientToServer,
    ),
    (
        0x0020,
        "CMSG_UNDRESSPLAYER",
        PacketDirection::ClientToServer,
    ),
    (0x0021, "CMSG_BEASTMASTER", PacketDirection::ClientToServer),
    (0x0022, "CMSG_GODMODE", PacketDirection::ClientToServer),
    (
        0x0027,
        "CMSG_SET_WORLDSTATE",
        PacketDirection::ClientToServer,
    ),
    (0x002D, "CMSG_SEND_EVENT", PacketDirection::ClientToServer),
    (
        0x0031,
        "CMSG_ADVANCE_SPAWN_TIME",
        PacketDirection::ClientToServer,
    ),
    (
        0x0033,
        "CMSG_AUTH_SRP6_BEGIN",
        PacketDirection::ClientToServer,
    ),
    (
        0x0034,
        "CMSG_AUTH_SRP6_PROOF",
        PacketDirection::ClientToServer,
    ),
    (
        0x0035,
        "CMSG_AUTH_SRP6_RECODE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0039,
        "SMSG_AUTH_SRP6_RESPONSE",
        PacketDirection::ServerToClient,
    ),
    (0x0070, "CMSG_GROUP_CANCEL", PacketDirection::ClientToServer),
    (
        0x0075,
        "CMSG_GROUP_UNINVITE",
        PacketDirection::ClientToServer,
    ),
    (
        0x00A8,
        "CMSG_CHANNEL_MODERATE",
        PacketDirection::ClientToServer,
    ),
    (
        0x02F9,
        "SMSG_MINIGAME_MOVE_FAILED",
        PacketDirection::ServerToClient,
    ),
    (
        0x0334,
        "CMSG_LOTTERY_QUERY_OBSOLETE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0335,
        "SMSG_LOTTERY_QUERY_RESULT_OBSOLETE",
        PacketDirection::ServerToClient,
    ),
    (
        0x0336,
        "CMSG_BUY_LOTTERY_TICKET_OBSOLETE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0337,
        "SMSG_LOTTERY_RESULT_OBSOLETE",
        PacketDirection::ServerToClient,
    ),
    (
        0x029A,
        "CMSG_GMTICKETSYSTEM_TOGGLE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0327,
        "CMSG_GM_UPDATE_TICKET_STATUS",
        PacketDirection::ClientToServer,
    ),
    (
        0x03CA,
        "CMSG_GM_SHOW_COMPLAINTS",
        PacketDirection::ClientToServer,
    ),
    (
        0x03D4,
        "CMSG_GET_CHANNEL_MEMBER_COUNT",
        PacketDirection::ClientToServer,
    ),
    (
        0x03A9,
        "SMSG_IGNORE_REQUIREMENTS_CHEAT",
        PacketDirection::ServerToClient,
    ),
    (
        0x0406,
        "SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT",
        PacketDirection::ServerToClient,
    ),
    (
        0x04FC,
        "SMSG_DEBUG_SERVER_GEO",
        PacketDirection::ServerToClient,
    ),
    (0x0449, "CMSG_SAVE_DANCE", PacketDirection::ClientToServer),
    (0x044D, "CMSG_LOAD_DANCES", PacketDirection::ClientToServer),
    (0x0454, "CMSG_DELETE_DANCE", PacketDirection::ClientToServer),
    (
        0x0456,
        "CMSG_LEARN_DANCE_MOVE",
        PacketDirection::ClientToServer,
    ),
    (
        0x0457,
        "CMSG_UNLEARN_DANCE_MOVE",
        PacketDirection::ClientToServer,
    ),
    (
        0x04F2,
        "SMSG_GMRESPONSE_CREATE_TICKET",
        PacketDirection::ServerToClient,
    ),
    (
        0x04F3,
        "CMSG_GMRESPONSE_CREATE_TICKET",
        PacketDirection::ClientToServer,
    ),
    (
        0x0513,
        "CMSG_DROP_NEW_CONNECTION",
        PacketDirection::ClientToServer,
    ),
];

const UMSG_ROWS: &[(u16, &str)] = &[
    (0x0080, "UMSG_UPDATE_GROUP_MEMBERS"),
    (0x0094, "UMSG_UPDATE_GUILD"),
    (0x02C0, "UMSG_DELETE_GUILD_CHARTER"),
    (0x04FE, "UMSG_UPDATE_GROUP_INFO"),
];

#[test]
fn every_implemented_catalog_direction_has_a_static_dispatch_arm() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let client_direction_count = opcode_catalog()
        .filter(|info| {
            info.codec_status() == CodecStatus::Implemented
                && info.direction().client_to_server() == DirectionClaim::Catalogued
        })
        .count();
    let server_direction_count = opcode_catalog()
        .filter(|info| {
            info.codec_status() == CodecStatus::Implemented
                && info.direction().server_to_client() == DirectionClaim::Catalogued
        })
        .count();
    assert_eq!(
        client_direction_count, 465,
        "update catalog C→S codec count"
    );
    assert_eq!(
        server_direction_count, 609,
        "update catalog S→C codec count"
    );
    let bidirectional_slot_count = opcode_catalog()
        .filter(|info| {
            info.codec_status() == CodecStatus::Implemented
                && info.direction().client_to_server() == DirectionClaim::Catalogued
                && info.direction().server_to_client() == DirectionClaim::Catalogued
        })
        .count();
    assert_eq!(bidirectional_slot_count, 51);
    assert_eq!(client_direction_count + server_direction_count, 1_074);
    assert_eq!(client_direction_count + server_direction_count + 16, 1_090);

    for info in opcode_catalog() {
        if info.codec_status() != CodecStatus::Implemented {
            continue;
        }

        let opcode = info.opcode();
        let direction = info.direction();
        if direction.client_to_server() == DirectionClaim::Catalogued {
            let result = decode_client_body(ClientOpcode::new(u32::from(opcode)), &[], &limits);
            assert!(
                !matches!(
                    result,
                    Err(DispatchError::ClientCodecNotRouted { .. } | DispatchError::Opcode(_))
                ),
                "implemented C→S catalog row 0x{opcode:04X} ({}) lacks a resolvable dispatch arm",
                info.canonical_name()
            );
        }

        if direction.server_to_client() == DirectionClaim::Catalogued {
            let result = decode_server_body(ServerOpcode::new(opcode), &[], &limits, &context);
            assert!(
                !matches!(
                    result,
                    Err(DispatchError::Opcode(_)
                        | DispatchError::ServerPayload(ServerPayloadError::CodecNotRouted { .. }))
                ),
                "implemented S→C catalog row 0x{opcode:04X} ({}) lacks a resolvable dispatch arm",
                info.canonical_name()
            );
        }
    }
}

#[test]
fn remaining_unimplemented_runtime_catalog_rows_are_counted_by_evidence_status() {
    let mut catalog_only = 0_usize;
    let mut layout_candidates = 0_usize;

    for line in include_str!("fixtures/spec_010/catalog.tsv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split('|').collect();
        let opcode_text = fields.first().expect("catalog row contains opcode");
        let opcode = u16::from_str_radix(opcode_text, 16)
            .expect("checked-in catalog opcodes are valid hexadecimal");
        let evidence_status = fields.get(4).expect("catalog row contains evidence status");
        let codec_status = fields.get(5).expect("catalog row contains codec status");

        if *codec_status != "Unimplemented" || opcode_info(u32::from(opcode)).is_none() {
            continue;
        }

        match *evidence_status {
            "CatalogOnly" => catalog_only += 1,
            "LayoutCandidate" => layout_candidates += 1,
            _ => {}
        }
    }

    assert_eq!(catalog_only, 0);
    assert_eq!(layout_candidates, 0);
    assert_eq!(catalog_only + layout_candidates, 0);
}

#[test]
fn bounded_catalog_only_reviews_remain_codec_free() {
    let fixture = include_str!("fixtures/spec_010/catalog.tsv");

    assert_eq!(REVIEWED_CATALOG_ONLY_ROWS.len(), 43);

    for (opcode, canonical_name, packet_direction) in REVIEWED_CATALOG_ONLY_ROWS {
        let prefix = format!("{opcode:04X}|");
        let row = fixture
            .lines()
            .skip(1)
            .find(|line| line.starts_with(&prefix))
            .expect("reviewed opcode is present in catalog fixture");
        let fields: Vec<_> = row.split('|').collect();
        assert_eq!(fields[1], *canonical_name);
        assert_eq!(fields[4], "ReviewedCatalogOnly");
        assert_eq!(fields[5], "Unimplemented");

        let info =
            opcode_info(u32::from(*opcode)).expect("reviewed row is a runtime catalog entry");
        assert_eq!(info.canonical_name(), *canonical_name);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        let (client_claim, server_claim) = match packet_direction {
            PacketDirection::ClientToServer => {
                (DirectionClaim::Catalogued, DirectionClaim::NotIndicated)
            }
            PacketDirection::ServerToClient => {
                (DirectionClaim::NotIndicated, DirectionClaim::Catalogued)
            }
        };
        assert_eq!(info.direction().client_to_server(), client_claim);
        assert_eq!(info.direction().server_to_client(), server_claim);
    }
}

#[test]
fn reviewed_umsg_catalog_rows_never_gain_typed_dispatch_routes() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (value, canonical_name) in UMSG_ROWS {
        let client = decode_client_body(ClientOpcode::new(u32::from(*value)), &[], &limits);
        assert!(
            matches!(
                client,
                Err(DispatchError::Opcode(OpcodeError::DirectionUnresolved {
                    canonical_name: actual,
                    direction: PacketDirection::ClientToServer,
                    ..
                })) if actual == *canonical_name
            ),
            "{canonical_name} remains unresolved for client-to-server dispatch"
        );

        let server = decode_server_body(ServerOpcode::new(*value), &[], &limits, &context);
        assert!(
            matches!(
                server,
                Err(DispatchError::Opcode(OpcodeError::DirectionUnresolved {
                    canonical_name: actual,
                    direction: PacketDirection::ServerToClient,
                    ..
                })) if actual == *canonical_name
            ),
            "{canonical_name} remains unresolved for server-to-client dispatch"
        );
    }
}
