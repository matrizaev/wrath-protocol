//! SPEC-068 dispatch coverage for admitted SPEC-037 trade routes.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::trade::{
    CmsgAcceptTrade, CmsgBeginTrade, CmsgBusyTrade, CmsgCancelTrade, CmsgClearTradeItem,
    CmsgIgnoreTrade, CmsgInitiateTrade, CmsgSetTradeGold, CmsgSetTradeItem, CmsgUnacceptTrade,
    SmsgTradeStatus,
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
        CmsgInitiateTrade::OPCODE => matches!(message, ClientWorldMessage::InitiateTrade(_)),
        CmsgBeginTrade::OPCODE => matches!(message, ClientWorldMessage::BeginTrade(_)),
        CmsgBusyTrade::OPCODE => matches!(message, ClientWorldMessage::BusyTrade(_)),
        CmsgIgnoreTrade::OPCODE => matches!(message, ClientWorldMessage::IgnoreTrade(_)),
        CmsgAcceptTrade::OPCODE => matches!(message, ClientWorldMessage::AcceptTrade(_)),
        CmsgUnacceptTrade::OPCODE => matches!(message, ClientWorldMessage::UnacceptTrade(_)),
        CmsgCancelTrade::OPCODE => matches!(message, ClientWorldMessage::CancelTrade(_)),
        CmsgSetTradeItem::OPCODE => matches!(message, ClientWorldMessage::SetTradeItem(_)),
        CmsgClearTradeItem::OPCODE => matches!(message, ClientWorldMessage::ClearTradeItem(_)),
        CmsgSetTradeGold::OPCODE => matches!(message, ClientWorldMessage::SetTradeGold(_)),
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public client dispatch"
)]
fn assert_client_route(opcode: ClientOpcode, body: &[u8]) {
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(1024))
        .expect("admitted trade client body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(
        client_variant_matches(opcode, &decoded),
        "dispatch variant matches trade opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed trade client body encodes"),
        body
    );
}

#[test]
fn client_trade_requests_route_through_owner_codecs() {
    let cases = [
        (
            CmsgInitiateTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-initiate-trade-full-guid.hex"),
        ),
        (
            CmsgBeginTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-begin-trade-empty.hex"),
        ),
        (
            CmsgBusyTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-busy-trade-empty.hex"),
        ),
        (
            CmsgIgnoreTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-ignore-trade-empty.hex"),
        ),
        (
            CmsgAcceptTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-accept-trade-state-index.hex"),
        ),
        (
            CmsgUnacceptTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-unaccept-trade-empty.hex"),
        ),
        (
            CmsgCancelTrade::OPCODE,
            include_str!("fixtures/spec_037/cmsg-cancel-trade-empty.hex"),
        ),
        (
            CmsgSetTradeItem::OPCODE,
            include_str!("fixtures/spec_037/cmsg-set-trade-item-raw-fields.hex"),
        ),
        (
            CmsgClearTradeItem::OPCODE,
            include_str!("fixtures/spec_037/cmsg-clear-trade-item-raw-slot.hex"),
        ),
        (
            CmsgSetTradeGold::OPCODE,
            include_str!("fixtures/spec_037/cmsg-set-trade-gold-raw-u32.hex"),
        ),
    ];
    for (raw_opcode, text) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        assert_client_route(opcode, &fixture(text));
    }
}

#[test]
fn server_trade_status_routes_all_suffix_branch_shapes() {
    let cases = [
        include_str!("fixtures/spec_037/status-00.hex"),
        include_str!("fixtures/spec_037/status-01.hex"),
        include_str!("fixtures/spec_037/status-02.hex"),
        include_str!("fixtures/spec_037/status-0b.hex"),
        include_str!("fixtures/spec_037/close-raw.hex"),
        include_str!("fixtures/spec_037/status-16.hex"),
        include_str!("fixtures/spec_037/status-17.hex"),
    ];
    for text in cases {
        let body = fixture(text);
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgTradeStatus::OPCODE),
            &body,
            &WorldDecodeLimits::new(1024),
            &context(),
        )
        .expect("admitted trade status body decodes");
        assert_eq!(decoded.opcode(), ServerOpcode::new(SmsgTradeStatus::OPCODE));
        assert!(matches!(
            decoded,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgTradeStatus(_))
        ));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed trade status body encodes"),
            body
        );
    }
}

#[test]
fn trade_status_branches_leave_logout_sibling() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-trade-status-branches-with-logout.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &context(),
    )
    .expect("all known trade-status branches end before logout sibling");
    let children = decoded.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 8);
    for child in children.iter().take(7) {
        assert_eq!(child.opcode(), ServerOpcode::new(SmsgTradeStatus::OPCODE));
        assert!(matches!(child, ServerWorldPayload::SmsgTradeStatus(_)));
    }
    assert_eq!(
        children.get(7).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}
