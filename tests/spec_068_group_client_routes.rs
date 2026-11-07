//! SPEC-068 dispatch coverage for admitted SPEC-042 client requests.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::framing::{ClientWorldMessage, WorldDecodeLimits, decode_client_body};
use wrath_protocol::world::messages::group::{
    CmsgGroupAccept, CmsgGroupAssistantLeader, CmsgGroupChangeSubGroup, CmsgGroupDecline,
    CmsgGroupDisband, CmsgGroupInvite, CmsgGroupRaidConvert, CmsgGroupSetLeader,
    CmsgGroupSwapSubGroup, CmsgGroupUninviteGuid, CmsgInstanceLockResponse,
    CmsgLfdPartyLockInfoRequest, CmsgLootMethod, CmsgMinimapPing, CmsgPartyAssignment,
    CmsgPartySilence, CmsgPartyUnsilence, CmsgRaidReadyCheck, CmsgRaidReadyCheckFinished,
    CmsgRaidTargetUpdate, CmsgRequestPartyMemberStats, CmsgRequestRaidInfo, CmsgResetInstances,
    CmsgSetRaidDifficulty, CmsgSetSavedInstanceExtend,
};
use wrath_protocol::world::opcode::ClientOpcode;

const GROUP_CLIENT_FIXTURES: [(u32, &str); 27] = [
    (
        CmsgGroupInvite::OPCODE,
        include_str!("fixtures/spec_042/group-invite-name-flags.hex"),
    ),
    (
        CmsgGroupAccept::OPCODE,
        include_str!("fixtures/spec_042/group-accept-roles-u32.hex"),
    ),
    (
        CmsgGroupDecline::OPCODE,
        include_str!("fixtures/spec_042/group-decline-empty.hex"),
    ),
    (
        CmsgGroupUninviteGuid::OPCODE,
        include_str!("fixtures/spec_042/group-uninvite-guid-name.hex"),
    ),
    (
        CmsgGroupSetLeader::OPCODE,
        include_str!("fixtures/spec_042/group-set-leader-full-guid.hex"),
    ),
    (
        CmsgLootMethod::OPCODE,
        include_str!("fixtures/spec_042/group-loot-method-raw-values.hex"),
    ),
    (
        CmsgGroupDisband::OPCODE,
        include_str!("fixtures/spec_042/group-disband-empty.hex"),
    ),
    (
        CmsgInstanceLockResponse::OPCODE,
        include_str!("fixtures/spec_042/instance-lock-raw-ff.hex"),
    ),
    (
        CmsgMinimapPing::OPCODE,
        include_str!("fixtures/spec_042/minimap-ping-client-coordinates.hex"),
    ),
    (
        CmsgGroupChangeSubGroup::OPCODE,
        include_str!("fixtures/spec_042/group-change-subgroup-raw-byte.hex"),
    ),
    (
        CmsgRequestPartyMemberStats::OPCODE,
        include_str!("fixtures/spec_042/request-party-member-stats-full-guid.hex"),
    ),
    (
        CmsgGroupSwapSubGroup::OPCODE,
        include_str!("fixtures/spec_042/group-swap-subgroup-two-names.hex"),
    ),
    (
        CmsgGroupRaidConvert::OPCODE,
        include_str!("fixtures/spec_042/group-raid-convert-empty.hex"),
    ),
    (
        CmsgGroupAssistantLeader::OPCODE,
        include_str!("fixtures/spec_042/group-assistant-raw-ff.hex"),
    ),
    (
        CmsgSetSavedInstanceExtend::OPCODE,
        include_str!("fixtures/spec_042/saved-instance-extend-raw-ff.hex"),
    ),
    (
        CmsgRequestRaidInfo::OPCODE,
        include_str!("fixtures/spec_042/request-raid-info-empty.hex"),
    ),
    (
        CmsgResetInstances::OPCODE,
        include_str!("fixtures/spec_042/reset-instances-empty.hex"),
    ),
    (
        CmsgRaidTargetUpdate::OPCODE,
        include_str!("fixtures/spec_042/raid-target-request-icons.hex"),
    ),
    (
        CmsgRaidTargetUpdate::OPCODE,
        include_str!("fixtures/spec_042/raid-target-set-raw-index.hex"),
    ),
    (
        CmsgRaidReadyCheck::OPCODE,
        include_str!("fixtures/spec_042/raid-ready-check-request-empty.hex"),
    ),
    (
        CmsgRaidReadyCheck::OPCODE,
        include_str!("fixtures/spec_042/raid-ready-check-answer-raw.hex"),
    ),
    (
        CmsgLfdPartyLockInfoRequest::OPCODE,
        include_str!("fixtures/spec_042/lfd-party-lock-info-request-empty.hex"),
    ),
    (
        CmsgPartyAssignment::OPCODE,
        include_str!("fixtures/spec_042/party-assignment-raw-values.hex"),
    ),
    (
        CmsgPartySilence::OPCODE,
        include_str!("fixtures/spec_042/party-silence-target-value.hex"),
    ),
    (
        CmsgPartyUnsilence::OPCODE,
        include_str!("fixtures/spec_042/party-unsilence-target-value.hex"),
    ),
    (
        CmsgRaidReadyCheckFinished::OPCODE,
        include_str!("fixtures/spec_042/ready-check-finished-client-empty.hex"),
    ),
    (
        CmsgSetRaidDifficulty::OPCODE,
        include_str!("fixtures/spec_042/raid-difficulty-client-raw.hex"),
    ),
];

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn client_variant_matches(opcode: ClientOpcode, message: &ClientWorldMessage) -> bool {
    match opcode.value() {
        CmsgGroupInvite::OPCODE => matches!(message, ClientWorldMessage::GroupInvite(_)),
        CmsgGroupAccept::OPCODE => matches!(message, ClientWorldMessage::GroupAccept(_)),
        CmsgGroupDecline::OPCODE => matches!(message, ClientWorldMessage::GroupDecline(_)),
        CmsgGroupUninviteGuid::OPCODE => {
            matches!(message, ClientWorldMessage::GroupUninviteGuid(_))
        }
        CmsgGroupSetLeader::OPCODE => matches!(message, ClientWorldMessage::GroupSetLeader(_)),
        CmsgLootMethod::OPCODE => matches!(message, ClientWorldMessage::LootMethod(_)),
        CmsgGroupDisband::OPCODE => matches!(message, ClientWorldMessage::GroupDisband(_)),
        CmsgInstanceLockResponse::OPCODE => {
            matches!(message, ClientWorldMessage::InstanceLockResponse(_))
        }
        CmsgMinimapPing::OPCODE => matches!(message, ClientWorldMessage::MinimapPingClient(_)),
        CmsgGroupChangeSubGroup::OPCODE => {
            matches!(message, ClientWorldMessage::GroupChangeSubGroup(_))
        }
        CmsgRequestPartyMemberStats::OPCODE => {
            matches!(message, ClientWorldMessage::RequestPartyMemberStats(_))
        }
        CmsgGroupSwapSubGroup::OPCODE => {
            matches!(message, ClientWorldMessage::GroupSwapSubGroup(_))
        }
        CmsgGroupRaidConvert::OPCODE => {
            matches!(message, ClientWorldMessage::GroupRaidConvert(_))
        }
        CmsgGroupAssistantLeader::OPCODE => {
            matches!(message, ClientWorldMessage::GroupAssistantLeader(_))
        }
        CmsgSetSavedInstanceExtend::OPCODE => {
            matches!(message, ClientWorldMessage::SetSavedInstanceExtend(_))
        }
        CmsgRequestRaidInfo::OPCODE => {
            matches!(message, ClientWorldMessage::RequestRaidInfo(_))
        }
        CmsgResetInstances::OPCODE => matches!(message, ClientWorldMessage::ResetInstances(_)),
        CmsgRaidTargetUpdate::OPCODE => {
            matches!(message, ClientWorldMessage::RaidTargetUpdateClient(_))
        }
        CmsgRaidReadyCheck::OPCODE => {
            matches!(message, ClientWorldMessage::RaidReadyCheckClient(_))
        }
        CmsgLfdPartyLockInfoRequest::OPCODE => {
            matches!(message, ClientWorldMessage::LfdPartyLockInfoRequest(_))
        }
        CmsgPartyAssignment::OPCODE => {
            matches!(message, ClientWorldMessage::PartyAssignment(_))
        }
        CmsgPartySilence::OPCODE => matches!(message, ClientWorldMessage::PartySilence(_)),
        CmsgPartyUnsilence::OPCODE => matches!(message, ClientWorldMessage::PartyUnsilence(_)),
        CmsgRaidReadyCheckFinished::OPCODE => {
            matches!(message, ClientWorldMessage::RaidReadyCheckFinishedClient(_))
        }
        CmsgSetRaidDifficulty::OPCODE => {
            matches!(message, ClientWorldMessage::SetRaidDifficultyClient(_))
        }
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner fixtures must pass public client dispatch and encoding"
)]
fn assert_client_route(raw_opcode: u32, text: &str, limits: &WorldDecodeLimits) {
    let opcode = ClientOpcode::new(raw_opcode);
    let body = fixture(text);
    let decoded =
        decode_client_body(opcode, &body, limits).expect("admitted group client body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(client_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed group client body encodes"),
        body
    );
}

#[test]
fn admitted_group_and_raid_client_requests_route_through_owner_codecs() {
    let limits = WorldDecodeLimits::new(4096);
    for (raw_opcode, text) in GROUP_CLIENT_FIXTURES {
        assert_client_route(raw_opcode, text, &limits);
    }
}
