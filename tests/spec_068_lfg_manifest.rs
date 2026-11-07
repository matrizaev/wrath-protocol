//! SPEC-068 manifest witnesses for all admitted SPEC-053 directions.

#![expect(
    clippy::expect_used,
    reason = "manifest and owner fixture literals are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use std::collections::BTreeSet;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::lfg::KickReasonContext;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const FIXTURES: &str = include_str!("fixtures/spec_053/bodies.hex");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

#[derive(Clone, Copy)]
struct Row<'a> {
    width: &'a str,
    opcode: &'a str,
    direction: &'a str,
    payload_type: &'a str,
    variant: &'a str,
    owner: &'a str,
    context: &'a str,
    encode_options: &'a str,
    fixture_refs: &'a str,
}

fn lfg_rows() -> Vec<Row<'static>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    lines
        .map(|line| {
            let fields: [&str; 10] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("manifest row has ten columns");
            let [
                _,
                width,
                opcode,
                direction,
                payload_type,
                variant,
                owner,
                context,
                encode_options,
                fixture_refs,
            ] = fields;
            Row {
                width,
                opcode,
                direction,
                payload_type,
                variant,
                owner,
                context,
                encode_options,
                fixture_refs,
            }
        })
        .filter(|row| row.owner == "SPEC-053")
        .collect()
}

fn opcode(row: Row<'_>) -> u16 {
    u16::from_str_radix(
        row.opcode
            .strip_prefix("0x")
            .expect("opcode has hex prefix"),
        16,
    )
    .expect("opcode fits u16")
}

fn client_descriptor(opcode: u16) -> (&'static str, &'static str) {
    let (payload, variant) = match opcode {
        0x0296 => ("CmsgLfgGetStatus", "LfgGetStatus"),
        0x035C => ("CmsgLfgJoin", "LfgJoin"),
        0x035D => ("CmsgLfgLeave", "LfgLeave"),
        0x035E => ("CmsgSearchLfgJoin", "SearchLfgJoin"),
        0x035F => ("CmsgSearchLfgLeave", "SearchLfgLeave"),
        0x0362 => ("CmsgLfgProposalResult", "LfgProposalResult"),
        0x0366 => ("CmsgSetLfgComment", "SetLfgComment"),
        0x036A => ("CmsgLfgSetRoles", "LfgSetRoles"),
        0x036C => ("CmsgLfgSetBootVote", "LfgSetBootVote"),
        0x036E => ("CmsgLfdPlayerLockInfoRequest", "LfdPlayerLockInfoRequest"),
        _ => panic!("unknown SPEC-053 client opcode {opcode:#06x}"),
    };
    (
        match payload {
            "CmsgLfgGetStatus" => "wrath_protocol::world::messages::lfg::CmsgLfgGetStatus",
            "CmsgLfgJoin" => "wrath_protocol::world::messages::lfg::CmsgLfgJoin",
            "CmsgLfgLeave" => "wrath_protocol::world::messages::lfg::CmsgLfgLeave",
            "CmsgSearchLfgJoin" => "wrath_protocol::world::messages::lfg::CmsgSearchLfgJoin",
            "CmsgSearchLfgLeave" => "wrath_protocol::world::messages::lfg::CmsgSearchLfgLeave",
            "CmsgLfgProposalResult" => {
                "wrath_protocol::world::messages::lfg::CmsgLfgProposalResult"
            }
            "CmsgSetLfgComment" => "wrath_protocol::world::messages::lfg::CmsgSetLfgComment",
            "CmsgLfgSetRoles" => "wrath_protocol::world::messages::lfg::CmsgLfgSetRoles",
            "CmsgLfgSetBootVote" => "wrath_protocol::world::messages::lfg::CmsgLfgSetBootVote",
            "CmsgLfdPlayerLockInfoRequest" => {
                "wrath_protocol::world::messages::lfg::CmsgLfdPlayerLockInfoRequest"
            }
            _ => unreachable!(),
        },
        match variant {
            "LfgGetStatus" => "wrath_protocol::world::framing::ClientWorldMessage::LfgGetStatus",
            "LfgJoin" => "wrath_protocol::world::framing::ClientWorldMessage::LfgJoin",
            "LfgLeave" => "wrath_protocol::world::framing::ClientWorldMessage::LfgLeave",
            "SearchLfgJoin" => "wrath_protocol::world::framing::ClientWorldMessage::SearchLfgJoin",
            "SearchLfgLeave" => {
                "wrath_protocol::world::framing::ClientWorldMessage::SearchLfgLeave"
            }
            "LfgProposalResult" => {
                "wrath_protocol::world::framing::ClientWorldMessage::LfgProposalResult"
            }
            "SetLfgComment" => "wrath_protocol::world::framing::ClientWorldMessage::SetLfgComment",
            "LfgSetRoles" => "wrath_protocol::world::framing::ClientWorldMessage::LfgSetRoles",
            "LfgSetBootVote" => {
                "wrath_protocol::world::framing::ClientWorldMessage::LfgSetBootVote"
            }
            "LfdPlayerLockInfoRequest" => {
                "wrath_protocol::world::framing::ClientWorldMessage::LfdPlayerLockInfoRequest"
            }
            _ => unreachable!(),
        },
    )
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x0296 => matches!(message, ClientWorldMessage::LfgGetStatus(_)),
        0x035C => matches!(message, ClientWorldMessage::LfgJoin(_)),
        0x035D => matches!(message, ClientWorldMessage::LfgLeave(_)),
        0x035E => matches!(message, ClientWorldMessage::SearchLfgJoin(_)),
        0x035F => matches!(message, ClientWorldMessage::SearchLfgLeave(_)),
        0x0362 => matches!(message, ClientWorldMessage::LfgProposalResult(_)),
        0x0366 => matches!(message, ClientWorldMessage::SetLfgComment(_)),
        0x036A => matches!(message, ClientWorldMessage::LfgSetRoles(_)),
        0x036C => matches!(message, ClientWorldMessage::LfgSetBootVote(_)),
        0x036E => matches!(message, ClientWorldMessage::LfdPlayerLockInfoRequest(_)),
        _ => false,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "explicit owner type and dispatch-variant table keeps all SPEC-053 routes reviewable"
)]
fn server_descriptor(opcode: u16) -> (&'static str, &'static str) {
    let variant = match opcode {
        0x01FF => "SmsgLfgPlayerReward",
        0x0293 => "SmsgLfgOfferContinue",
        0x02BB => "SmsgLfgRoleChosen",
        0x0360 => "SmsgUpdateLfgList",
        0x0361 => "SmsgLfgProposalUpdate",
        0x0363 => "SmsgLfgRoleCheckUpdate",
        0x0364 => "SmsgLfgJoinResult",
        0x0365 => "SmsgLfgQueueStatus",
        0x0367 => "SmsgLfgUpdatePlayer",
        0x0368 => "SmsgLfgUpdateParty",
        0x0369 => "SmsgLfgUpdateSearch",
        0x036D => "SmsgLfgBootProposalUpdate",
        0x036F => "SmsgLfgPlayerInfo",
        0x0372 => "SmsgLfgPartyInfo",
        0x0398 => "SmsgLfgDisabled",
        0x03C5 => "SmsgKickReason",
        0x0515 => "SmsgOpenLfgDungeonFinder",
        _ => panic!("unknown SPEC-053 server opcode {opcode:#06x}"),
    };
    let payload = match variant {
        "SmsgLfgPlayerReward" => "SmsgLfgPlayerReward",
        "SmsgLfgOfferContinue" => "SmsgLfgOfferContinue",
        "SmsgLfgRoleChosen" => "SmsgLfgRoleChosen",
        "SmsgUpdateLfgList" => "SmsgUpdateLfgList",
        "SmsgLfgProposalUpdate" => "SmsgLfgProposalUpdate",
        "SmsgLfgRoleCheckUpdate" => "SmsgLfgRoleCheckUpdate",
        "SmsgLfgJoinResult" => "SmsgLfgJoinResult",
        "SmsgLfgQueueStatus" => "SmsgLfgQueueStatus",
        "SmsgLfgUpdatePlayer" => "SmsgLfgUpdatePlayer",
        "SmsgLfgUpdateParty" => "SmsgLfgUpdateParty",
        "SmsgLfgUpdateSearch" => "SmsgLfgUpdateSearch",
        "SmsgLfgBootProposalUpdate" => "SmsgLfgBootProposalUpdate",
        "SmsgLfgPlayerInfo" => "SmsgLfgPlayerInfo",
        "SmsgLfgPartyInfo" => "SmsgLfgPartyInfo",
        "SmsgLfgDisabled" => "SmsgLfgDisabled",
        "SmsgKickReason" => "SmsgKickReason",
        "SmsgOpenLfgDungeonFinder" => "SmsgOpenLfgDungeonFinder",
        _ => unreachable!(),
    };
    let payload_type = match payload {
        "SmsgLfgPlayerReward" => "wrath_protocol::world::messages::lfg::SmsgLfgPlayerReward",
        "SmsgLfgOfferContinue" => "wrath_protocol::world::messages::lfg::SmsgLfgOfferContinue",
        "SmsgLfgRoleChosen" => "wrath_protocol::world::messages::lfg::SmsgLfgRoleChosen",
        "SmsgUpdateLfgList" => "wrath_protocol::world::messages::lfg::SmsgUpdateLfgList",
        "SmsgLfgProposalUpdate" => "wrath_protocol::world::messages::lfg::SmsgLfgProposalUpdate",
        "SmsgLfgRoleCheckUpdate" => "wrath_protocol::world::messages::lfg::SmsgLfgRoleCheckUpdate",
        "SmsgLfgJoinResult" => "wrath_protocol::world::messages::lfg::SmsgLfgJoinResult",
        "SmsgLfgQueueStatus" => "wrath_protocol::world::messages::lfg::SmsgLfgQueueStatus",
        "SmsgLfgUpdatePlayer" => "wrath_protocol::world::messages::lfg::SmsgLfgUpdatePlayer",
        "SmsgLfgUpdateParty" => "wrath_protocol::world::messages::lfg::SmsgLfgUpdateParty",
        "SmsgLfgUpdateSearch" => "wrath_protocol::world::messages::lfg::SmsgLfgUpdateSearch",
        "SmsgLfgBootProposalUpdate" => {
            "wrath_protocol::world::messages::lfg::SmsgLfgBootProposalUpdate"
        }
        "SmsgLfgPlayerInfo" => "wrath_protocol::world::messages::lfg::SmsgLfgPlayerInfo",
        "SmsgLfgPartyInfo" => "wrath_protocol::world::messages::lfg::SmsgLfgPartyInfo",
        "SmsgLfgDisabled" => "wrath_protocol::world::messages::lfg::SmsgLfgDisabled",
        "SmsgKickReason" => "wrath_protocol::world::messages::lfg::SmsgKickReason",
        "SmsgOpenLfgDungeonFinder" => {
            "wrath_protocol::world::messages::lfg::SmsgOpenLfgDungeonFinder"
        }
        _ => unreachable!(),
    };
    (
        payload_type,
        match variant {
            "SmsgLfgPlayerReward" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgPlayerReward"
            }
            "SmsgLfgOfferContinue" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgOfferContinue"
            }
            "SmsgLfgRoleChosen" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgRoleChosen"
            }
            "SmsgUpdateLfgList" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUpdateLfgList"
            }
            "SmsgLfgProposalUpdate" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgProposalUpdate"
            }
            "SmsgLfgRoleCheckUpdate" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgRoleCheckUpdate"
            }
            "SmsgLfgJoinResult" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgJoinResult"
            }
            "SmsgLfgQueueStatus" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgQueueStatus"
            }
            "SmsgLfgUpdatePlayer" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgUpdatePlayer"
            }
            "SmsgLfgUpdateParty" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgUpdateParty"
            }
            "SmsgLfgUpdateSearch" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgUpdateSearch"
            }
            "SmsgLfgBootProposalUpdate" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgBootProposalUpdate"
            }
            "SmsgLfgPlayerInfo" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgPlayerInfo"
            }
            "SmsgLfgPartyInfo" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgPartyInfo"
            }
            "SmsgLfgDisabled" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgLfgDisabled"
            }
            "SmsgKickReason" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgKickReason"
            }
            "SmsgOpenLfgDungeonFinder" => {
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgOpenLfgDungeonFinder"
            }
            _ => unreachable!(),
        },
    )
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x01FF => matches!(payload, ServerWorldPayload::SmsgLfgPlayerReward(_)),
        0x0293 => matches!(payload, ServerWorldPayload::SmsgLfgOfferContinue(_)),
        0x02BB => matches!(payload, ServerWorldPayload::SmsgLfgRoleChosen(_)),
        0x0360 => matches!(payload, ServerWorldPayload::SmsgUpdateLfgList(_)),
        0x0361 => matches!(payload, ServerWorldPayload::SmsgLfgProposalUpdate(_)),
        0x0363 => matches!(payload, ServerWorldPayload::SmsgLfgRoleCheckUpdate(_)),
        0x0364 => matches!(payload, ServerWorldPayload::SmsgLfgJoinResult(_)),
        0x0365 => matches!(payload, ServerWorldPayload::SmsgLfgQueueStatus(_)),
        0x0367 => matches!(payload, ServerWorldPayload::SmsgLfgUpdatePlayer(_)),
        0x0368 => matches!(payload, ServerWorldPayload::SmsgLfgUpdateParty(_)),
        0x0369 => matches!(payload, ServerWorldPayload::SmsgLfgUpdateSearch(_)),
        0x036D => matches!(payload, ServerWorldPayload::SmsgLfgBootProposalUpdate(_)),
        0x036F => matches!(payload, ServerWorldPayload::SmsgLfgPlayerInfo(_)),
        0x0372 => matches!(payload, ServerWorldPayload::SmsgLfgPartyInfo(_)),
        0x0398 => matches!(payload, ServerWorldPayload::SmsgLfgDisabled(_)),
        0x03C5 => matches!(payload, ServerWorldPayload::SmsgKickReason(_)),
        0x0515 => matches!(payload, ServerWorldPayload::SmsgOpenLfgDungeonFinder(_)),
        _ => false,
    }
}

fn fixture_body(id: &str) -> Vec<u8> {
    let (_, text) = FIXTURES
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.split_once('|').map_or(*key, |(canonical, _)| canonical) == id)
        .unwrap_or_else(|| panic!("missing SPEC-053 fixture {id}"));
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn fixture_context(row: Row<'_>, fixture_id: &str) -> Vec<KickReasonContext> {
    if row.context == "empty" {
        return Vec::new();
    }
    let mappings = row
        .context
        .strip_prefix("per_fixture:")
        .expect("nonempty context uses explicit per-fixture mapping");
    let context = mappings
        .split(',')
        .find_map(|mapping| {
            let (id, context) = mapping.split_once('=')?;
            (id == fixture_id).then_some(context)
        })
        .expect("fixture context is listed in manifest");
    vec![match context {
        "InactiveOrSuspended" => KickReasonContext::InactiveOrSuspended,
        "Active" => KickReasonContext::Active,
        _ => panic!("unknown kick-reason context {context}"),
    }]
}

#[test]
fn every_spec_053_manifest_direction_routes_all_owner_fixtures() {
    let rows = lfg_rows();
    assert_eq!(rows.len(), 27);
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 10);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 17);

    let limits = WorldDecodeLimits::new(1_048_576);
    let mut direction_keys = BTreeSet::new();
    let mut all_fixture_ids = BTreeSet::new();
    let mut fixture_count = 0;

    for row in rows {
        assert_eq!(row.owner, "SPEC-053");
        assert_eq!(row.encode_options, "ZlibCompressionLevel::None");
        let opcode = opcode(row);
        assert!(direction_keys.insert((opcode, row.direction)));
        let refs: Vec<(&str, &str)> = row
            .fixture_refs
            .split(';')
            .map(|reference| {
                reference
                    .split_once('@')
                    .expect("fixture reference has path")
            })
            .collect();
        assert_ne!(refs.len(), 0);

        match row.direction {
            "C2S" => {
                assert_eq!(row.width, "32");
                assert_eq!(row.context, "none");
                let descriptor = client_descriptor(opcode);
                assert_eq!(
                    row.payload_type, descriptor.0,
                    "client payload type at {opcode:#06x}"
                );
                assert_eq!(row.variant, descriptor.1);
                for (fixture_id, path) in refs {
                    assert_eq!(path, "tests/fixtures/spec_053/bodies.hex");
                    assert!(all_fixture_ids.insert(fixture_id));
                    let body = fixture_body(fixture_id);
                    let decoded =
                        decode_client_body(ClientOpcode::new(u32::from(opcode)), &body, &limits)
                            .expect("manifest C2S fixture decodes through public dispatch");
                    assert_eq!(decoded.opcode().value(), u32::from(opcode));
                    assert!(client_variant_matches(&decoded, opcode));
                    assert_eq!(
                        decoded
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("manifest C2S body encodes"),
                        body
                    );
                    fixture_count += 1;
                }
            }
            "S2C" => {
                assert_eq!(row.width, "16");
                let descriptor = server_descriptor(opcode);
                assert_eq!(row.payload_type, descriptor.0);
                assert_eq!(row.variant, descriptor.1);
                for (fixture_id, path) in refs {
                    assert_eq!(path, "tests/fixtures/spec_053/bodies.hex");
                    assert!(all_fixture_ids.insert(fixture_id));
                    let body = fixture_body(fixture_id);
                    let contexts = fixture_context(row, fixture_id);
                    let context = ServerDecodeContext {
                        expected_addon_counts: &[],
                        kick_reason_contexts: &contexts,
                    };
                    let decoded =
                        decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
                            .expect("manifest S2C fixture decodes through public dispatch");
                    let ServerWorldMessage::Payload(payload) = &decoded else {
                        panic!("ordinary LFG route decoded as compound envelope");
                    };
                    assert_eq!(decoded.opcode().value(), opcode);
                    assert!(server_variant_matches(payload, opcode));
                    assert_eq!(
                        decoded
                            .prepare_body(ZlibCompressionLevel::None)
                            .expect("manifest S2C body prepares")
                            .body(),
                        body
                    );
                    fixture_count += 1;
                }
            }
            direction => panic!("invalid SPEC-053 direction {direction}"),
        }
    }

    assert_eq!(direction_keys.len(), 27);
    assert_eq!(fixture_count, 47, "all owner route fixtures are listed");
    assert_eq!(all_fixture_ids.len(), 47, "fixture references are unique");
}
