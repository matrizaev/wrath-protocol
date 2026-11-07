//! SPEC-068 dispatch coverage for fixed-layout SPEC-042 server replies.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{ServerWorldMessage, WorldDecodeLimits, decode_server_body};
use wrath_protocol::world::messages::group::{
    SmsgEchoPartySquelch, SmsgGroupActionThrottled, SmsgGroupCancel, SmsgGroupDecline,
    SmsgGroupDestroyed, SmsgGroupInvite, SmsgGroupJoinedBattleground, SmsgGroupList,
    SmsgGroupSetLeader, SmsgGroupUninvite, SmsgInstanceDifficulty, SmsgInstanceReset,
    SmsgInstanceResetFailed, SmsgInstanceSaveCreated, SmsgMinimapPing, SmsgNotifyPartySquelch,
    SmsgPartyCommandResult, SmsgPartyMemberStats, SmsgPartyMemberStatsFull, SmsgRaidGroupOnly,
    SmsgRaidInstanceInfo, SmsgRaidInstanceMessage, SmsgRaidReadyCheck, SmsgRaidReadyCheckError,
    SmsgRaidReadyCheckFinished, SmsgRealGroupUpdate, SmsgResetFailedNotify, SmsgSetPhaseShift,
    SmsgSetRaidDifficulty, SmsgUpdateInstanceEncounterUnit, SmsgUpdateInstanceOwnership,
    SmsgUpdateLastInstance,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::ServerOpcode;

const GROUP_SERVER_FIXTURES: [(u16, &str); 46] = [
    (
        SmsgGroupDestroyed::OPCODE,
        include_str!("fixtures/spec_042/group-destroyed-empty.hex"),
    ),
    (
        SmsgGroupUninvite::OPCODE,
        include_str!("fixtures/spec_042/group-uninvite-empty.hex"),
    ),
    (
        SmsgRaidReadyCheckFinished::OPCODE,
        include_str!("fixtures/spec_042/ready-check-finished-server-empty.hex"),
    ),
    (
        SmsgRaidReadyCheckError::OPCODE,
        include_str!("fixtures/spec_042/raid-ready-check-error-empty.hex"),
    ),
    (
        SmsgGroupActionThrottled::OPCODE,
        include_str!("fixtures/spec_042/group-action-throttled-empty.hex"),
    ),
    (
        SmsgResetFailedNotify::OPCODE,
        include_str!("fixtures/spec_042/reset-failed-notify-empty.hex"),
    ),
    (
        SmsgRaidGroupOnly::OPCODE,
        include_str!("fixtures/spec_042/raid-group-only-reason-4.hex"),
    ),
    (
        SmsgInstanceSaveCreated::OPCODE,
        include_str!("fixtures/spec_042/instance-save-created-raw-u32.hex"),
    ),
    (
        SmsgInstanceReset::OPCODE,
        include_str!("fixtures/spec_042/instance-reset-map-max.hex"),
    ),
    (
        SmsgInstanceResetFailed::OPCODE,
        include_str!("fixtures/spec_042/instance-reset-failed-raw-max.hex"),
    ),
    (
        SmsgUpdateLastInstance::OPCODE,
        include_str!("fixtures/spec_042/update-last-instance-map-max.hex"),
    ),
    (
        SmsgUpdateInstanceOwnership::OPCODE,
        include_str!("fixtures/spec_042/instance-ownership-raw-u32.hex"),
    ),
    (
        SmsgInstanceDifficulty::OPCODE,
        include_str!("fixtures/spec_042/instance-difficulty-native-words.hex"),
    ),
    (
        SmsgSetPhaseShift::OPCODE,
        include_str!("fixtures/spec_042/phase-shift-raw-u32.hex"),
    ),
    (
        SmsgNotifyPartySquelch::OPCODE,
        include_str!("fixtures/spec_042/notify-party-squelch-value.hex"),
    ),
    (
        SmsgEchoPartySquelch::OPCODE,
        include_str!("fixtures/spec_042/echo-party-squelch-guid-state.hex"),
    ),
    (
        SmsgGroupCancel::OPCODE,
        include_str!("fixtures/spec_042/group-cancel-name.hex"),
    ),
    (
        SmsgGroupDecline::OPCODE,
        include_str!("fixtures/spec_042/group-decline-name.hex"),
    ),
    (
        SmsgGroupSetLeader::OPCODE,
        include_str!("fixtures/spec_042/server-group-set-leader-name.hex"),
    ),
    (
        SmsgMinimapPing::OPCODE,
        include_str!("fixtures/spec_042/minimap-ping-server-guid-coordinates.hex"),
    ),
    (
        SmsgRealGroupUpdate::OPCODE,
        include_str!("fixtures/spec_042/real-group-update-raw-flags.hex"),
    ),
    (
        SmsgRaidReadyCheck::OPCODE,
        include_str!("fixtures/spec_042/raid-ready-check-initiator.hex"),
    ),
    (
        SmsgSetRaidDifficulty::OPCODE,
        include_str!("fixtures/spec_042/raid-difficulty-server-raw-words.hex"),
    ),
    (
        SmsgPartyCommandResult::OPCODE,
        include_str!("fixtures/spec_042/party-command-result-value-word.hex"),
    ),
    (
        SmsgGroupJoinedBattleground::OPCODE,
        include_str!("fixtures/spec_042/group-joined-battleground-result-no-guid.hex"),
    ),
    (
        SmsgGroupJoinedBattleground::OPCODE,
        include_str!("fixtures/spec_042/group-joined-battleground-result-second-guid.hex"),
    ),
    (
        SmsgRaidInstanceInfo::OPCODE,
        include_str!("fixtures/spec_042/raid-instance-info-empty.hex"),
    ),
    (
        SmsgRaidInstanceInfo::OPCODE,
        include_str!("fixtures/spec_042/raid-instance-info-two-raw-records.hex"),
    ),
    (
        SmsgRaidInstanceMessage::OPCODE,
        include_str!("fixtures/spec_042/raid-instance-message-raw-words.hex"),
    ),
    (
        SmsgRaidInstanceMessage::OPCODE,
        include_str!("fixtures/spec_042/raid-instance-message-welcome-raw-flags.hex"),
    ),
    (
        SmsgGroupInvite::OPCODE,
        include_str!("fixtures/spec_042/group-invite-response-zero.hex"),
    ),
    (
        SmsgGroupInvite::OPCODE,
        include_str!("fixtures/spec_042/group-invite-response-multiple.hex"),
    ),
    (
        SmsgGroupList::OPCODE,
        include_str!("fixtures/spec_042/group-list-empty-roster.hex"),
    ),
    (
        SmsgGroupList::OPCODE,
        include_str!("fixtures/spec_042/group-list-lfg-one-member-loot.hex"),
    ),
    (
        SmsgGroupList::OPCODE,
        include_str!("fixtures/spec_042/group-list-lfg-two-members-loot.hex"),
    ),
    (
        SmsgPartyMemberStats::OPCODE,
        include_str!("fixtures/spec_042/party-stats-mask-current-health.hex"),
    ),
    (
        SmsgPartyMemberStats::OPCODE,
        include_str!("fixtures/spec_042/party-stats-all-fields-unknown-mask-bits.hex"),
    ),
    (
        SmsgPartyMemberStatsFull::OPCODE,
        include_str!("fixtures/spec_042/party-stats-full-leading-byte-all-fields.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-0-engage.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-1-disengage-native.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-2-priority-native.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-3-add-timer.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-4-enable-objective.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-5-update-objective.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-6-disable-objective.hex"),
    ),
    (
        SmsgUpdateInstanceEncounterUnit::OPCODE,
        include_str!("fixtures/spec_042/encounter-frame-7-refresh-empty.hex"),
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

fn context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

fn variant_matches(opcode: ServerOpcode, message: &ServerWorldMessage) -> bool {
    let ServerWorldMessage::Payload(payload) = message else {
        return false;
    };
    match opcode.value() {
        SmsgGroupDestroyed::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupDestroyed(_))
        }
        SmsgGroupUninvite::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupUninvite(_))
        }
        SmsgRaidReadyCheckFinished::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidReadyCheckFinished(_))
        }
        SmsgRaidReadyCheckError::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidReadyCheckError(_))
        }
        SmsgGroupActionThrottled::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupActionThrottled(_))
        }
        SmsgResetFailedNotify::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgResetFailedNotify(_))
        }
        SmsgRaidGroupOnly::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidGroupOnly(_))
        }
        SmsgInstanceSaveCreated::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgInstanceSaveCreated(_))
        }
        SmsgInstanceReset::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgInstanceReset(_))
        }
        SmsgInstanceResetFailed::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgInstanceResetFailed(_))
        }
        SmsgUpdateLastInstance::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgUpdateLastInstance(_))
        }
        SmsgUpdateInstanceOwnership::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgUpdateInstanceOwnership(_))
        }
        SmsgInstanceDifficulty::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgInstanceDifficulty(_))
        }
        SmsgSetPhaseShift::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgSetPhaseShift(_))
        }
        SmsgNotifyPartySquelch::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgNotifyPartySquelch(_))
        }
        SmsgEchoPartySquelch::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgEchoPartySquelch(_))
        }
        SmsgGroupCancel::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupCancel(_))
        }
        SmsgGroupDecline::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupDecline(_))
        }
        SmsgGroupSetLeader::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupSetLeader(_))
        }
        SmsgMinimapPing::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgMinimapPing(_))
        }
        SmsgRealGroupUpdate::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRealGroupUpdate(_))
        }
        SmsgRaidReadyCheck::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidReadyCheck(_))
        }
        SmsgSetRaidDifficulty::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgSetRaidDifficulty(_))
        }
        _ => extended_variant_matches(opcode, payload),
    }
}

fn extended_variant_matches(opcode: ServerOpcode, payload: &ServerWorldPayload) -> bool {
    match opcode.value() {
        SmsgPartyCommandResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgPartyCommandResult(_))
        }
        SmsgGroupJoinedBattleground::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGroupJoinedBattleground(_))
        }
        SmsgRaidInstanceInfo::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidInstanceInfo(_))
        }
        SmsgRaidInstanceMessage::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgRaidInstanceMessage(_))
        }
        SmsgGroupInvite::OPCODE => matches!(payload, ServerWorldPayload::SmsgGroupInvite(_)),
        SmsgGroupList::OPCODE => matches!(payload, ServerWorldPayload::SmsgGroupList(_)),
        SmsgPartyMemberStats::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgPartyMemberStats(_))
        }
        SmsgPartyMemberStatsFull::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgPartyMemberStatsFull(_))
        }
        SmsgUpdateInstanceEncounterUnit::OPCODE => {
            matches!(
                payload,
                ServerWorldPayload::SmsgUpdateInstanceEncounterUnit(_)
            )
        }
        _ => false,
    }
}

fn with_logout_sibling(opcode: ServerOpcode, body: &[u8]) -> Vec<u8> {
    let mut compound = Vec::new();
    compound.extend_from_slice(&opcode.value().to_le_bytes());
    compound.extend_from_slice(body);
    compound.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    compound
}

#[test]
fn fixed_group_and_raid_replies_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    for (raw_opcode, text) in GROUP_SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
            .expect("admitted group server body routes");
        assert_eq!(decoded.opcode(), opcode);
        assert!(variant_matches(opcode, &decoded));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed group server body encodes"),
            body
        );

        let compound_body = with_logout_sibling(opcode, &body);
        let compound =
            SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
                .expect("group reply leaves logout sibling at owner boundary");
        let children = compound.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("group child exists").opcode(),
            opcode
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}
