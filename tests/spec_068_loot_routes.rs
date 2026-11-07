//! SPEC-068 dispatch coverage for admitted SPEC-036 loot routes.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::loot::{
    CmsgAutostoreLootItem, CmsgLoot, CmsgLootMasterGive, CmsgLootMoney, CmsgLootRelease,
    CmsgLootRoll, CmsgOptOutOfLoot, CmsgStoreLootInSlot, MsgRandomRollClient, MsgRandomRollServer,
    SmsgLootAllPassed, SmsgLootClearMoney, SmsgLootItemNotify, SmsgLootList, SmsgLootMasterList,
    SmsgLootMoneyNotify, SmsgLootReleaseResponse, SmsgLootRemoved, SmsgLootResponse, SmsgLootRoll,
    SmsgLootRollWon, SmsgLootSlotChanged, SmsgLootStartRoll,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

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

fn client_variant_matches(opcode: ClientOpcode, message: &ClientWorldMessage) -> bool {
    match opcode.value() {
        CmsgAutostoreLootItem::OPCODE => {
            matches!(message, ClientWorldMessage::AutostoreLootItem(_))
        }
        CmsgStoreLootInSlot::OPCODE => matches!(message, ClientWorldMessage::StoreLootInSlot(_)),
        CmsgLoot::OPCODE => matches!(message, ClientWorldMessage::Loot(_)),
        CmsgLootMoney::OPCODE => matches!(message, ClientWorldMessage::LootMoney(_)),
        CmsgLootRelease::OPCODE => matches!(message, ClientWorldMessage::LootRelease(_)),
        value if value == MsgRandomRollClient::OPCODE => {
            matches!(message, ClientWorldMessage::RandomRollClient(_))
        }
        CmsgLootRoll::OPCODE => matches!(message, ClientWorldMessage::LootRoll(_)),
        CmsgLootMasterGive::OPCODE => matches!(message, ClientWorldMessage::LootMasterGive(_)),
        CmsgOptOutOfLoot::OPCODE => matches!(message, ClientWorldMessage::OptOutOfLoot(_)),
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public client dispatch"
)]
fn assert_client_route(opcode: ClientOpcode, body: &[u8]) {
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(1024))
        .expect("admitted loot client body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(
        client_variant_matches(opcode, &decoded),
        "dispatch variant matches loot opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed loot client body encodes"),
        body
    );
}

fn server_variant_matches(opcode: ServerOpcode, payload: &ServerWorldPayload) -> bool {
    match opcode.value() {
        SmsgLootResponse::OPCODE => matches!(payload, ServerWorldPayload::SmsgLootResponse(_)),
        SmsgLootReleaseResponse::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootReleaseResponse(_))
        }
        SmsgLootRemoved::OPCODE => matches!(payload, ServerWorldPayload::SmsgLootRemoved(_)),
        SmsgLootMoneyNotify::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootMoneyNotify(_))
        }
        SmsgLootItemNotify::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootItemNotify(_))
        }
        SmsgLootClearMoney::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootClearMoney(_))
        }
        MsgRandomRollServer::OPCODE => {
            matches!(payload, ServerWorldPayload::RandomRollServer(_))
        }
        SmsgLootAllPassed::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootAllPassed(_))
        }
        SmsgLootRollWon::OPCODE => matches!(payload, ServerWorldPayload::SmsgLootRollWon(_)),
        SmsgLootStartRoll::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootStartRoll(_))
        }
        SmsgLootRoll::OPCODE => matches!(payload, ServerWorldPayload::SmsgLootRoll(_)),
        SmsgLootMasterList::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootMasterList(_))
        }
        SmsgLootList::OPCODE => matches!(payload, ServerWorldPayload::SmsgLootList(_)),
        SmsgLootSlotChanged::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgLootSlotChanged(_))
        }
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public server dispatch"
)]
fn assert_server_route(opcode: ServerOpcode, body: &[u8]) {
    let decoded = decode_server_body(opcode, body, &WorldDecodeLimits::new(1024), &context())
        .expect("admitted loot server body decodes");
    assert_eq!(decoded.opcode(), opcode);
    let has_expected_variant = match &decoded {
        ServerWorldMessage::Payload(payload) => server_variant_matches(opcode, payload),
        ServerWorldMessage::MultiplePackets(_) => false,
    };
    assert!(
        has_expected_variant,
        "dispatch variant matches loot opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed loot server body encodes"),
        body
    );
}

#[test]
fn client_loot_requests_route_through_owner_codecs() {
    let cases: [(ClientOpcode, &str); 9] = [
        (
            ClientOpcode::new(CmsgAutostoreLootItem::OPCODE),
            include_str!("fixtures/spec_036/autostore-loot-item-raw-slot.hex"),
        ),
        (
            ClientOpcode::new(CmsgStoreLootInSlot::OPCODE),
            include_str!("fixtures/spec_036/store-loot-in-slot-three-octets.hex"),
        ),
        (
            ClientOpcode::new(CmsgLoot::OPCODE),
            include_str!("fixtures/spec_036/loot-request-full-guid.hex"),
        ),
        (
            ClientOpcode::new(CmsgLootMoney::OPCODE),
            include_str!("fixtures/spec_036/loot-money-empty.hex"),
        ),
        (
            ClientOpcode::new(CmsgLootRelease::OPCODE),
            include_str!("fixtures/spec_036/loot-release-request-full-guid.hex"),
        ),
        (
            ClientOpcode::new(MsgRandomRollClient::OPCODE),
            include_str!("fixtures/spec_036/random-roll-client-raw-bounds.hex"),
        ),
        (
            ClientOpcode::new(CmsgLootRoll::OPCODE),
            include_str!("fixtures/spec_036/loot-roll-request-raw-vote.hex"),
        ),
        (
            ClientOpcode::new(CmsgLootMasterGive::OPCODE),
            include_str!("fixtures/spec_036/loot-master-give-two-full-guids.hex"),
        ),
        (
            ClientOpcode::new(CmsgOptOutOfLoot::OPCODE),
            include_str!("fixtures/spec_036/opt-out-raw-u32.hex"),
        ),
    ];
    for (opcode, text) in cases {
        assert_client_route(opcode, &fixture(text));
    }
}

#[test]
fn server_loot_replies_route_through_owner_codecs() {
    let cases = [
        (
            SmsgLootResponse::OPCODE,
            include_str!("fixtures/spec_036/loot-error-didnt-kill-10b.hex"),
        ),
        (
            SmsgLootResponse::OPCODE,
            include_str!("fixtures/spec_036/loot-empty-success.hex"),
        ),
        (
            SmsgLootResponse::OPCODE,
            include_str!("fixtures/spec_036/loot-two-items-raw-fields.hex"),
        ),
        (
            SmsgLootReleaseResponse::OPCODE,
            include_str!("fixtures/spec_036/loot-release-response-raw-result.hex"),
        ),
        (
            SmsgLootRemoved::OPCODE,
            include_str!("fixtures/spec_036/loot-removed-raw-slot.hex"),
        ),
        (
            SmsgLootMoneyNotify::OPCODE,
            include_str!("fixtures/spec_036/loot-money-notify-raw-byte.hex"),
        ),
        (
            SmsgLootItemNotify::OPCODE,
            include_str!("fixtures/spec_036/loot-item-notify-raw-cstring.hex"),
        ),
        (
            SmsgLootClearMoney::OPCODE,
            include_str!("fixtures/spec_036/clear-money-empty.hex"),
        ),
        (
            MsgRandomRollServer::OPCODE,
            include_str!("fixtures/spec_036/random-roll-server-full-guid.hex"),
        ),
        (
            SmsgLootAllPassed::OPCODE,
            include_str!("fixtures/spec_036/loot-all-passed-raw-fields.hex"),
        ),
        (
            SmsgLootRollWon::OPCODE,
            include_str!("fixtures/spec_036/loot-roll-won-raw-values.hex"),
        ),
        (
            SmsgLootStartRoll::OPCODE,
            include_str!("fixtures/spec_036/loot-start-roll-native-37-byte.hex"),
        ),
        (
            SmsgLootRoll::OPCODE,
            include_str!("fixtures/spec_036/loot-roll-raw-bytes.hex"),
        ),
        (
            SmsgLootMasterList::OPCODE,
            include_str!("fixtures/spec_036/loot-master-list-two-guid.hex"),
        ),
        (
            SmsgLootList::OPCODE,
            include_str!("fixtures/spec_036/loot-list-packed-guids.hex"),
        ),
        (
            SmsgLootSlotChanged::OPCODE,
            include_str!("fixtures/spec_036/loot-slot-changed-five-raw-words.hex"),
        ),
    ];
    for (opcode, text) in cases {
        assert_server_route(ServerOpcode::new(opcode), &fixture(text));
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "table-driven witnesses cover every loot child boundary and response branch"
)]
#[test]
fn loot_children_leave_logout_siblings_at_owner_boundaries() {
    let limits = WorldDecodeLimits::new(1024);
    let decode_context = context();
    let cases = [
        (
            SmsgLootResponse::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-error-with-logout.hex"),
        ),
        (
            SmsgLootResponse::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-empty-success-with-logout.hex"
            ),
        ),
        (
            SmsgLootResponse::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-two-items-with-logout.hex"),
        ),
        (
            SmsgLootReleaseResponse::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-release-response-with-logout.hex"
            ),
        ),
        (
            SmsgLootRemoved::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-removed-with-logout.hex"),
        ),
        (
            SmsgLootMoneyNotify::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-money-notify-with-logout.hex"
            ),
        ),
        (
            SmsgLootItemNotify::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-item-notify-with-logout.hex"
            ),
        ),
        (
            SmsgLootClearMoney::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-clear-money-with-logout.hex"
            ),
        ),
        (
            MsgRandomRollServer::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-random-roll-server-with-logout.hex"
            ),
        ),
        (
            SmsgLootAllPassed::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-all-passed-with-logout.hex"),
        ),
        (
            SmsgLootRollWon::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-roll-won-with-logout.hex"),
        ),
        (
            SmsgLootStartRoll::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-start-roll-with-logout.hex"),
        ),
        (
            SmsgLootRoll::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-roll-with-logout.hex"),
        ),
        (
            SmsgLootMasterList::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-master-list-with-logout.hex"
            ),
        ),
        (
            SmsgLootList::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-loot-list-with-logout.hex"),
        ),
        (
            SmsgLootSlotChanged::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-loot-slot-changed-with-logout.hex"
            ),
        ),
    ];
    for (opcode, text) in cases {
        let body = fixture(text);
        let decoded =
            SmsgMultiplePackets::decode_body_with_context(&body, &limits, &decode_context)
                .expect("typed loot child leaves its sibling boundary");
        let children = decoded.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        let loot_child = children.first().expect("loot child exists");
        assert_eq!(loot_child.opcode(), ServerOpcode::new(opcode));
        assert!(
            server_variant_matches(ServerOpcode::new(opcode), loot_child),
            "compound dispatch preserves loot variant for {opcode:#06x}"
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}
