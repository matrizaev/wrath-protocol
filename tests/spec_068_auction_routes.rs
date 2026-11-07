//! SPEC-068 dispatch coverage for admitted SPEC-038 auction routes.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::auction::{
    CmsgAuctionHello, CmsgAuctionListBidderItems, CmsgAuctionListItems, CmsgAuctionListOwnerItems,
    CmsgAuctionListPendingSales, CmsgAuctionPlaceBid, SmsgAuctionBidderListResult,
    SmsgAuctionBidderNotification, SmsgAuctionCommandResult, SmsgAuctionHello,
    SmsgAuctionListPendingSales, SmsgAuctionListResult, SmsgAuctionOwnerListResult,
    SmsgAuctionOwnerNotification, SmsgAuctionRemovedNotification,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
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
        CmsgAuctionHello::OPCODE => matches!(message, ClientWorldMessage::AuctionHello(_)),
        CmsgAuctionListItems::OPCODE => {
            matches!(message, ClientWorldMessage::AuctionListItems(_))
        }
        CmsgAuctionListOwnerItems::OPCODE => {
            matches!(message, ClientWorldMessage::AuctionListOwnerItems(_))
        }
        CmsgAuctionPlaceBid::OPCODE => matches!(message, ClientWorldMessage::AuctionPlaceBid(_)),
        CmsgAuctionListBidderItems::OPCODE => {
            matches!(message, ClientWorldMessage::AuctionListBidderItems(_))
        }
        CmsgAuctionListPendingSales::OPCODE => {
            matches!(message, ClientWorldMessage::AuctionListPendingSales(_))
        }
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public client dispatch"
)]
fn assert_client_route(opcode: ClientOpcode, body: &[u8]) {
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(4096))
        .expect("admitted auction client body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(
        client_variant_matches(opcode, &decoded),
        "dispatch variant matches auction opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed auction client body encodes"),
        body
    );
}

fn server_variant_matches(opcode: ServerOpcode, payload: &ServerWorldPayload) -> bool {
    match opcode.value() {
        SmsgAuctionHello::OPCODE => matches!(payload, ServerWorldPayload::SmsgAuctionHello(_)),
        SmsgAuctionCommandResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionCommandResult(_))
        }
        SmsgAuctionListResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionListResult(_))
        }
        SmsgAuctionOwnerListResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionOwnerListResult(_))
        }
        SmsgAuctionBidderNotification::OPCODE => {
            matches!(
                payload,
                ServerWorldPayload::SmsgAuctionBidderNotification(_)
            )
        }
        SmsgAuctionOwnerNotification::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionOwnerNotification(_))
        }
        SmsgAuctionBidderListResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionBidderListResult(_))
        }
        SmsgAuctionRemovedNotification::OPCODE => {
            matches!(
                payload,
                ServerWorldPayload::SmsgAuctionRemovedNotification(_)
            )
        }
        SmsgAuctionListPendingSales::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgAuctionListPendingSales(_))
        }
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public server dispatch"
)]
fn assert_server_route(opcode: ServerOpcode, body: &[u8]) {
    let decoded = decode_server_body(opcode, body, &WorldDecodeLimits::new(4096), &context())
        .expect("admitted auction server body decodes");
    assert_eq!(decoded.opcode(), opcode);
    let has_expected_variant = match &decoded {
        ServerWorldMessage::Payload(payload) => server_variant_matches(opcode, payload),
        ServerWorldMessage::MultiplePackets(_) => false,
    };
    assert!(
        has_expected_variant,
        "dispatch variant matches auction opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed auction server body encodes"),
        body
    );
}

#[test]
fn client_auction_requests_route_through_owner_codecs() {
    let cases = [
        (
            CmsgAuctionHello::OPCODE,
            include_str!("fixtures/spec_038/S038-0255-CS-HELLO-READ.hex"),
        ),
        (
            CmsgAuctionListItems::OPCODE,
            include_str!("fixtures/spec_038/S038-0258-CS-SEARCH-FILTERS-READ.hex"),
        ),
        (
            CmsgAuctionListOwnerItems::OPCODE,
            include_str!("fixtures/spec_038/S038-0259-CS-OWNER-LIST-READ.hex"),
        ),
        (
            CmsgAuctionPlaceBid::OPCODE,
            include_str!("fixtures/spec_038/S038-025A-CS-PLACE-BID-READ.hex"),
        ),
        (
            CmsgAuctionListBidderItems::OPCODE,
            include_str!("fixtures/spec_038/S038-0264-CS-BIDDER-LIST-READ.hex"),
        ),
        (
            CmsgAuctionListPendingSales::OPCODE,
            include_str!("fixtures/spec_038/S038-048F-CS-PENDING-SALES-REQUEST-READ.hex"),
        ),
    ];
    for (raw_opcode, text) in cases {
        assert_client_route(ClientOpcode::new(raw_opcode), &fixture(text));
    }
}

#[test]
fn server_auction_messages_route_through_owner_codecs() {
    let cases = [
        (
            SmsgAuctionHello::OPCODE,
            include_str!("fixtures/spec_038/S038-0255-SC-HELLO-READ.hex"),
        ),
        (
            SmsgAuctionCommandResult::OPCODE,
            include_str!("fixtures/spec_038/S038-025B-SC-HIGHER-BID-READ.hex"),
        ),
        (
            SmsgAuctionCommandResult::OPCODE,
            include_str!("fixtures/spec_038/S038-025B-SC-INVENTORY-ERROR-READ.hex"),
        ),
        (
            SmsgAuctionListResult::OPCODE,
            include_str!("fixtures/spec_038/S038-025C-SC-TWO-RECORDS-READ.hex"),
        ),
        (
            SmsgAuctionOwnerListResult::OPCODE,
            include_str!("fixtures/spec_038/S038-025D-SC-EMPTY-LIST-READ.hex"),
        ),
        (
            SmsgAuctionBidderNotification::OPCODE,
            include_str!("fixtures/spec_038/S038-025E-SC-BIDDER-NOTIFICATION-READ.hex"),
        ),
        (
            SmsgAuctionOwnerNotification::OPCODE,
            include_str!("fixtures/spec_038/S038-025F-SC-OWNER-NOTIFICATION-READ.hex"),
        ),
        (
            SmsgAuctionBidderListResult::OPCODE,
            include_str!("fixtures/spec_038/S038-0265-SC-TWO-RECORDS-READ.hex"),
        ),
        (
            SmsgAuctionRemovedNotification::OPCODE,
            include_str!("fixtures/spec_038/S038-028D-SC-REMOVED-NOTIFICATION-READ.hex"),
        ),
        (
            SmsgAuctionListPendingSales::OPCODE,
            include_str!("fixtures/spec_038/S038-0490-SC-ONE-PENDING-SALE-READ.hex"),
        ),
    ];
    for (opcode, text) in cases {
        assert_server_route(ServerOpcode::new(opcode), &fixture(text));
    }
}

#[test]
fn auction_children_leave_logout_siblings_after_counted_and_fixed_bodies() {
    let cases = [
        (
            ServerOpcode::new(SmsgAuctionHello::OPCODE),
            include_str!("fixtures/spec_038/S038-0255-SC-HELLO-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionCommandResult::OPCODE),
            include_str!("fixtures/spec_038/S038-025B-SC-HIGHER-BID-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionListResult::OPCODE),
            include_str!("fixtures/spec_038/S038-025C-SC-TWO-RECORDS-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionOwnerListResult::OPCODE),
            include_str!("fixtures/spec_038/S038-025D-SC-TWO-RECORDS-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionBidderNotification::OPCODE),
            include_str!("fixtures/spec_038/S038-025E-SC-BIDDER-NOTIFICATION-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionOwnerNotification::OPCODE),
            include_str!("fixtures/spec_038/S038-025F-SC-OWNER-NOTIFICATION-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionBidderListResult::OPCODE),
            include_str!("fixtures/spec_038/S038-0265-SC-TWO-RECORDS-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionRemovedNotification::OPCODE),
            include_str!("fixtures/spec_038/S038-028D-SC-REMOVED-NOTIFICATION-READ.hex"),
        ),
        (
            ServerOpcode::new(SmsgAuctionListPendingSales::OPCODE),
            include_str!("fixtures/spec_038/S038-0490-SC-ONE-PENDING-SALE-READ.hex"),
        ),
    ];
    let mut compound_body = Vec::new();
    for (opcode, text) in cases {
        compound_body.extend_from_slice(&opcode.value().to_le_bytes());
        compound_body.extend(fixture(text));
    }
    compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &compound_body,
        &WorldDecodeLimits::new(4096),
        &context(),
    )
    .expect("auction children consume exact owner boundaries");
    let children = decoded.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 10);
    for (child, (opcode, _)) in children.iter().take(9).zip(cases.iter()) {
        assert_eq!(child.opcode(), *opcode);
        assert!(
            server_variant_matches(*opcode, child),
            "compound dispatcher retains auction variant for {opcode:?}"
        );
    }
    assert_eq!(
        children.get(9).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}
