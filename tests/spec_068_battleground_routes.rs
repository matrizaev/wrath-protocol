//! SPEC-068 public dispatch coverage for SPEC-051 battleground/PvP payloads.

use proptest::prelude::{any, proptest};
use proptest::prop_assert_eq;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClientKind {
    AreaSpiritHealerQueue,
    BattlefieldList,
    BattlefieldMgrEntryInviteResponse,
    BattlefieldMgrExitRequest,
    BattlefieldMgrQueueRequest,
    BattlefieldMgrQueueInviteResponse,
    BattlefieldPort,
    BattlefieldStatus,
    BattlemasterHello,
    BattlemasterJoinArena,
    BattlemasterJoin,
    LeaveBattlefield,
    ReportPvpAfk,
    TogglePvp,
    InspectHonorStats,
    BattlegroundPlayerPositions,
    PvpLogData,
}

#[derive(Clone, Copy)]
struct ClientCase {
    opcode: u32,
    fixture: &'static str,
    kind: ClientKind,
}

#[expect(
    clippy::panic,
    reason = "an unexpected routed variant indicates a test dispatch mismatch"
)]
fn client_kind(message: &ClientWorldMessage) -> ClientKind {
    match message {
        ClientWorldMessage::AreaSpiritHealerQueue(_) => ClientKind::AreaSpiritHealerQueue,
        ClientWorldMessage::BattlefieldList(_) => ClientKind::BattlefieldList,
        ClientWorldMessage::BattlefieldMgrEntryInviteResponse(_) => {
            ClientKind::BattlefieldMgrEntryInviteResponse
        }
        ClientWorldMessage::BattlefieldMgrExitRequest(_) => ClientKind::BattlefieldMgrExitRequest,
        ClientWorldMessage::BattlefieldMgrQueueRequest(_) => ClientKind::BattlefieldMgrQueueRequest,
        ClientWorldMessage::BattlefieldMgrQueueInviteResponse(_) => {
            ClientKind::BattlefieldMgrQueueInviteResponse
        }
        ClientWorldMessage::BattlefieldPort(_) => ClientKind::BattlefieldPort,
        ClientWorldMessage::BattlefieldStatus(_) => ClientKind::BattlefieldStatus,
        ClientWorldMessage::BattlemasterHello(_) => ClientKind::BattlemasterHello,
        ClientWorldMessage::BattlemasterJoinArena(_) => ClientKind::BattlemasterJoinArena,
        ClientWorldMessage::BattlemasterJoin(_) => ClientKind::BattlemasterJoin,
        ClientWorldMessage::LeaveBattlefield(_) => ClientKind::LeaveBattlefield,
        ClientWorldMessage::ReportPvpAfk(_) => ClientKind::ReportPvpAfk,
        ClientWorldMessage::TogglePvp(_) => ClientKind::TogglePvp,
        ClientWorldMessage::InspectHonorStatsClient(_) => ClientKind::InspectHonorStats,
        ClientWorldMessage::BattlegroundPlayerPositionsClient(_) => {
            ClientKind::BattlegroundPlayerPositions
        }
        ClientWorldMessage::PvpLogDataClient(_) => ClientKind::PvpLogData,
        _ => panic!("unexpected client dispatch variant: {message:?}"),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ServerKind {
    BattlefieldPortDenied,
    RemovedFromPvpQueue,
    BattlefieldList,
    PvpCredit,
    BattlefieldStatus,
    InspectHonorStats,
    PvpLogData,
    AreaSpiritHealerTime,
    BattlegroundPlayerPositions,
    BattlegroundPlayerJoined,
    BattlegroundPlayerLeft,
    ReportPvpAfkResult,
    BattlegroundInfoThrottled,
    BattlefieldMgrEntryInvite,
    BattlefieldMgrEntered,
    BattlefieldMgrQueueInvite,
    BattlefieldMgrQueueRequestResponse,
    BattlefieldMgrEjectPending,
    BattlefieldMgrEjected,
    BattlefieldMgrStateChange,
}

#[derive(Clone, Copy)]
struct ServerCase {
    opcode: u16,
    fixture: &'static str,
    kind: ServerKind,
}

#[expect(
    clippy::panic,
    reason = "an unexpected routed variant indicates a test dispatch mismatch"
)]
fn server_kind(payload: &ServerWorldPayload) -> ServerKind {
    match payload {
        ServerWorldPayload::SmsgBattlefieldPortDenied(_) => ServerKind::BattlefieldPortDenied,
        ServerWorldPayload::SmsgRemovedFromPvpQueue(_) => ServerKind::RemovedFromPvpQueue,
        ServerWorldPayload::SmsgBattlefieldList(_) => ServerKind::BattlefieldList,
        ServerWorldPayload::SmsgPvpCredit(_) => ServerKind::PvpCredit,
        ServerWorldPayload::SmsgBattlefieldStatus(_) => ServerKind::BattlefieldStatus,
        ServerWorldPayload::SmsgInspectHonorStats(_) => ServerKind::InspectHonorStats,
        ServerWorldPayload::SmsgPvpLogData(_) => ServerKind::PvpLogData,
        ServerWorldPayload::SmsgAreaSpiritHealerTime(_) => ServerKind::AreaSpiritHealerTime,
        ServerWorldPayload::SmsgBattlegroundPlayerPositions(_) => {
            ServerKind::BattlegroundPlayerPositions
        }
        ServerWorldPayload::SmsgBattlegroundPlayerJoined(_) => ServerKind::BattlegroundPlayerJoined,
        ServerWorldPayload::SmsgBattlegroundPlayerLeft(_) => ServerKind::BattlegroundPlayerLeft,
        ServerWorldPayload::SmsgReportPvpAfkResult(_) => ServerKind::ReportPvpAfkResult,
        ServerWorldPayload::SmsgBattlegroundInfoThrottled(_) => {
            ServerKind::BattlegroundInfoThrottled
        }
        ServerWorldPayload::SmsgBattlefieldMgrEntryInvite(_) => {
            ServerKind::BattlefieldMgrEntryInvite
        }
        ServerWorldPayload::SmsgBattlefieldMgrEntered(_) => ServerKind::BattlefieldMgrEntered,
        ServerWorldPayload::SmsgBattlefieldMgrQueueInvite(_) => {
            ServerKind::BattlefieldMgrQueueInvite
        }
        ServerWorldPayload::SmsgBattlefieldMgrQueueRequestResponse(_) => {
            ServerKind::BattlefieldMgrQueueRequestResponse
        }
        ServerWorldPayload::SmsgBattlefieldMgrEjectPending(_) => {
            ServerKind::BattlefieldMgrEjectPending
        }
        ServerWorldPayload::SmsgBattlefieldMgrEjected(_) => ServerKind::BattlefieldMgrEjected,
        ServerWorldPayload::SmsgBattlefieldMgrStateChange(_) => {
            ServerKind::BattlefieldMgrStateChange
        }
        _ => panic!("unexpected server payload variant: {payload:?}"),
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in route fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn client_cases() -> [ClientCase; 18] {
    [
        ClientCase {
            opcode: 0x02E3,
            fixture: include_str!("fixtures/spec_051/cmsg-area-spirit-healer-queue.hex"),
            kind: ClientKind::AreaSpiritHealerQueue,
        },
        ClientCase {
            opcode: 0x023C,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-list.hex"),
            kind: ClientKind::BattlefieldList,
        },
        ClientCase {
            opcode: 0x04DF,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-mgr-entry-response.hex"),
            kind: ClientKind::BattlefieldMgrEntryInviteResponse,
        },
        ClientCase {
            opcode: 0x04E7,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-mgr-exit-request.hex"),
            kind: ClientKind::BattlefieldMgrExitRequest,
        },
        ClientCase {
            opcode: 0x04E3,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-mgr-queue-request.hex"),
            kind: ClientKind::BattlefieldMgrQueueRequest,
        },
        ClientCase {
            opcode: 0x04E2,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-mgr-queue-response.hex"),
            kind: ClientKind::BattlefieldMgrQueueInviteResponse,
        },
        ClientCase {
            opcode: 0x02D5,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-port.hex"),
            kind: ClientKind::BattlefieldPort,
        },
        ClientCase {
            opcode: 0x02D3,
            fixture: include_str!("fixtures/spec_051/cmsg-battlefield-status-empty.hex"),
            kind: ClientKind::BattlefieldStatus,
        },
        ClientCase {
            opcode: 0x02D7,
            fixture: include_str!("fixtures/spec_051/cmsg-battlemaster-hello.hex"),
            kind: ClientKind::BattlemasterHello,
        },
        ClientCase {
            opcode: 0x0358,
            fixture: include_str!("fixtures/spec_051/cmsg-battlemaster-join-arena.hex"),
            kind: ClientKind::BattlemasterJoinArena,
        },
        ClientCase {
            opcode: 0x02EE,
            fixture: include_str!("fixtures/spec_051/cmsg-battlemaster-join.hex"),
            kind: ClientKind::BattlemasterJoin,
        },
        ClientCase {
            opcode: 0x02E1,
            fixture: include_str!("fixtures/spec_051/cmsg-leave-battlefield.hex"),
            kind: ClientKind::LeaveBattlefield,
        },
        ClientCase {
            opcode: 0x03E4,
            fixture: include_str!("fixtures/spec_051/cmsg-report-pvp-afk.hex"),
            kind: ClientKind::ReportPvpAfk,
        },
        ClientCase {
            opcode: 0x0253,
            fixture: include_str!("fixtures/spec_051/cmsg-toggle-pvp-empty.hex"),
            kind: ClientKind::TogglePvp,
        },
        ClientCase {
            opcode: 0x0253,
            fixture: include_str!("fixtures/spec_051/cmsg-toggle-pvp-raw.hex"),
            kind: ClientKind::TogglePvp,
        },
        ClientCase {
            opcode: 0x02D6,
            fixture: include_str!("fixtures/spec_051/msg-inspect-honor-client.hex"),
            kind: ClientKind::InspectHonorStats,
        },
        ClientCase {
            opcode: 0x02E9,
            fixture: include_str!("fixtures/spec_051/msg-player-positions-client-empty.hex"),
            kind: ClientKind::BattlegroundPlayerPositions,
        },
        ClientCase {
            opcode: 0x02E0,
            fixture: include_str!("fixtures/spec_051/msg-pvp-log-client-empty.hex"),
            kind: ClientKind::PvpLogData,
        },
    ]
}

#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive route fixture table remains auditable by opcode"
)]
fn server_cases() -> [ServerCase; 27] {
    [
        ServerCase {
            opcode: 0x014B,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-port-denied-empty.hex"),
            kind: ServerKind::BattlefieldPortDenied,
        },
        ServerCase {
            opcode: 0x0170,
            fixture: include_str!("fixtures/spec_051/smsg-removed-from-pvp-queue-zero.hex"),
            kind: ServerKind::RemovedFromPvpQueue,
        },
        ServerCase {
            opcode: 0x023D,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-list-multiple.hex"),
            kind: ServerKind::BattlefieldList,
        },
        ServerCase {
            opcode: 0x023D,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-list-random.hex"),
            kind: ServerKind::BattlefieldList,
        },
        ServerCase {
            opcode: 0x028C,
            fixture: include_str!("fixtures/spec_051/smsg-pvp-credit.hex"),
            kind: ServerKind::PvpCredit,
        },
        ServerCase {
            opcode: 0x02D4,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-status-none.hex"),
            kind: ServerKind::BattlefieldStatus,
        },
        ServerCase {
            opcode: 0x02D4,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-status-wait-queue.hex"),
            kind: ServerKind::BattlefieldStatus,
        },
        ServerCase {
            opcode: 0x02D4,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-status-wait-join.hex"),
            kind: ServerKind::BattlefieldStatus,
        },
        ServerCase {
            opcode: 0x02D4,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-status-in-progress.hex"),
            kind: ServerKind::BattlefieldStatus,
        },
        ServerCase {
            opcode: 0x02D4,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-status-unknown.hex"),
            kind: ServerKind::BattlefieldStatus,
        },
        ServerCase {
            opcode: 0x02D6,
            fixture: include_str!(
                "fixtures/spec_051/msg-inspect-honor-server-native-mixed-width.hex"
            ),
            kind: ServerKind::InspectHonorStats,
        },
        ServerCase {
            opcode: 0x02E0,
            fixture: include_str!("fixtures/spec_051/smsg-pvp-log-battleground.hex"),
            kind: ServerKind::PvpLogData,
        },
        ServerCase {
            opcode: 0x02E0,
            fixture: include_str!("fixtures/spec_051/smsg-pvp-log-arena.hex"),
            kind: ServerKind::PvpLogData,
        },
        ServerCase {
            opcode: 0x02E4,
            fixture: include_str!("fixtures/spec_051/smsg-area-spirit-healer-time.hex"),
            kind: ServerKind::AreaSpiritHealerTime,
        },
        ServerCase {
            opcode: 0x02E9,
            fixture: include_str!("fixtures/spec_051/msg-player-positions-server-empty.hex"),
            kind: ServerKind::BattlegroundPlayerPositions,
        },
        ServerCase {
            opcode: 0x02E9,
            fixture: include_str!("fixtures/spec_051/msg-player-positions-server-multiple.hex"),
            kind: ServerKind::BattlegroundPlayerPositions,
        },
        ServerCase {
            opcode: 0x02EC,
            fixture: include_str!("fixtures/spec_051/smsg-player-joined.hex"),
            kind: ServerKind::BattlegroundPlayerJoined,
        },
        ServerCase {
            opcode: 0x02ED,
            fixture: include_str!("fixtures/spec_051/smsg-player-left.hex"),
            kind: ServerKind::BattlegroundPlayerLeft,
        },
        ServerCase {
            opcode: 0x03E5,
            fixture: include_str!("fixtures/spec_051/smsg-report-pvp-afk-result.hex"),
            kind: ServerKind::ReportPvpAfkResult,
        },
        ServerCase {
            opcode: 0x04A6,
            fixture: include_str!("fixtures/spec_051/smsg-battleground-info-throttled-empty.hex"),
            kind: ServerKind::BattlegroundInfoThrottled,
        },
        ServerCase {
            opcode: 0x04DE,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-entry-invite.hex"),
            kind: ServerKind::BattlefieldMgrEntryInvite,
        },
        ServerCase {
            opcode: 0x04E0,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-entered.hex"),
            kind: ServerKind::BattlefieldMgrEntered,
        },
        ServerCase {
            opcode: 0x04E1,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-queue-invite.hex"),
            kind: ServerKind::BattlefieldMgrQueueInvite,
        },
        ServerCase {
            opcode: 0x04E4,
            fixture: include_str!(
                "fixtures/spec_051/smsg-battlefield-mgr-queue-request-response.hex"
            ),
            kind: ServerKind::BattlefieldMgrQueueRequestResponse,
        },
        ServerCase {
            opcode: 0x04E5,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-eject-pending.hex"),
            kind: ServerKind::BattlefieldMgrEjectPending,
        },
        ServerCase {
            opcode: 0x04E6,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-ejected.hex"),
            kind: ServerKind::BattlefieldMgrEjected,
        },
        ServerCase {
            opcode: 0x04E8,
            fixture: include_str!("fixtures/spec_051/smsg-battlefield-mgr-state-change.hex"),
            kind: ServerKind::BattlefieldMgrStateChange,
        },
    ]
}

const EMPTY_CONTEXT: ServerDecodeContext<'static> = ServerDecodeContext {
    expected_addon_counts: &[],
    kick_reason_contexts: &[],
};

#[test]
fn admitted_battleground_client_routes_match_independent_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in client_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_client_body(ClientOpcode::new(case.opcode), &body, &limits)
            .expect("SPEC-051 client fixture routes through typed dispatch");
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert_eq!(client_kind(&decoded), case.kind);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("routed client payload re-encodes through owner codec"),
            body
        );
    }
}

#[test]
fn admitted_battleground_server_routes_and_compound_siblings_match_owner_boundaries() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in server_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_server_body(
            ServerOpcode::new(case.opcode),
            &body,
            &limits,
            &EMPTY_CONTEXT,
        )
        .expect("SPEC-051 server fixture routes through typed dispatch");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary battleground opcode became a compound message");
        };
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert_eq!(server_kind(payload), case.kind);
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("routed server payload prepares through owner codec");
        assert_eq!(prepared.opcode().value(), case.opcode);
        assert_eq!(prepared.body_len(), body.len());
        assert_eq!(prepared.body(), body);

        let mut compound = vec![
            u8::try_from(case.opcode & 0x00FF).unwrap(),
            u8::try_from(case.opcode >> 8).unwrap(),
        ];
        compound.extend_from_slice(&body);
        compound.extend_from_slice(&[0x4D, 0x00]);
        let decoded_compound = decode_server_body(
            ServerOpcode::new(0x04CD),
            &compound,
            &limits,
            &EMPTY_CONTEXT,
        )
        .expect("fixed or count-bounded battleground child leaves logout sibling");
        let ServerWorldMessage::MultiplePackets(packets) = decoded_compound else {
            panic!("0x04CD did not decode as compound payload");
        };
        let children = packets.sequence(0).expect("root compound sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(case.opcode))
        );
        assert_eq!(
            children.get(1).map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(0x004D))
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_battleground_dispatch_bodies_remain_bounded(
        body in proptest::collection::vec(any::<u8>(), 0..128)
    ) {
        let limits = WorldDecodeLimits::new(1_048_576);
        let client_opcodes = [
            0x02E3, 0x023C, 0x04DF, 0x04E7, 0x04E3, 0x04E2, 0x02D5, 0x02D3, 0x02D7,
            0x0358, 0x02EE, 0x02E1, 0x03E4, 0x0253, 0x02D6, 0x02E9, 0x02E0,
        ];
        for opcode in client_opcodes {
            if let Ok(message) = decode_client_body(ClientOpcode::new(opcode), &body, &limits) {
                let encoded = message
                    .clone()
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("successful client dispatch remains encodable");
                let decoded = decode_client_body(ClientOpcode::new(opcode), &encoded, &limits)
                    .expect("encoded client dispatch decodes again");
                prop_assert_eq!(decoded, message);
            }
        }

        let server_opcodes = [
            0x014B, 0x0170, 0x023D, 0x028C, 0x02D4, 0x02D6, 0x02E0, 0x02E4, 0x02E9,
            0x02EC, 0x02ED, 0x03E5, 0x04A6, 0x04DE, 0x04E0, 0x04E1, 0x04E4, 0x04E5,
            0x04E6, 0x04E8,
        ];
        for opcode in server_opcodes {
            if let Ok(message) = decode_server_body(
                ServerOpcode::new(opcode),
                &body,
                &limits,
                &EMPTY_CONTEXT,
            ) {
                let encoded = message
                    .clone()
                    .prepare_body(ZlibCompressionLevel::None)
                    .expect("successful server dispatch remains preparable");
                let decoded = decode_server_body(
                    ServerOpcode::new(opcode),
                    encoded.body(),
                    &limits,
                    &EMPTY_CONTEXT,
                )
                .expect("prepared server dispatch decodes again");
                prop_assert_eq!(decoded, message);
            }
        }
    }
}
