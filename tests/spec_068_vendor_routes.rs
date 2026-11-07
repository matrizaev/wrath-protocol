//! SPEC-068 dispatch coverage for admitted SPEC-035 vendor routes.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::vendor::{
    CmsgAuctionSellItem, CmsgAutobankItem, CmsgAutostoreBankItem, CmsgBankerActivate,
    CmsgBuyBankSlot, CmsgBuyItem, CmsgBuyItemInSlot, CmsgBuybackItem, CmsgListInventory,
    CmsgRepairItem, CmsgSellItem, CmsgTrainerBuySpell, CmsgTrainerList, SmsgBuyBankSlotResult,
    SmsgBuyItem, SmsgListInventory, SmsgSellItem, SmsgShowBank, SmsgTrainerBuyFailed,
    SmsgTrainerBuySucceeded, SmsgTrainerList,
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
        CmsgListInventory::OPCODE => matches!(message, ClientWorldMessage::ListInventory(_)),
        CmsgSellItem::OPCODE => matches!(message, ClientWorldMessage::SellItem(_)),
        CmsgBuyItem::OPCODE => matches!(message, ClientWorldMessage::BuyItem(_)),
        CmsgBuyItemInSlot::OPCODE => matches!(message, ClientWorldMessage::BuyItemInSlot(_)),
        CmsgTrainerList::OPCODE => matches!(message, ClientWorldMessage::TrainerList(_)),
        CmsgTrainerBuySpell::OPCODE => matches!(message, ClientWorldMessage::TrainerBuySpell(_)),
        CmsgBankerActivate::OPCODE => matches!(message, ClientWorldMessage::BankerActivate(_)),
        CmsgBuyBankSlot::OPCODE => matches!(message, ClientWorldMessage::BuyBankSlot(_)),
        CmsgAuctionSellItem::OPCODE => matches!(message, ClientWorldMessage::AuctionSellItem(_)),
        CmsgAutostoreBankItem::OPCODE => {
            matches!(message, ClientWorldMessage::AutostoreBankItem(_))
        }
        CmsgAutobankItem::OPCODE => matches!(message, ClientWorldMessage::AutobankItem(_)),
        CmsgBuybackItem::OPCODE => matches!(message, ClientWorldMessage::BuybackItem(_)),
        CmsgRepairItem::OPCODE => matches!(message, ClientWorldMessage::RepairItem(_)),
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public client dispatch"
)]
fn assert_client_route(opcode: ClientOpcode, body: &[u8]) {
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(1024))
        .expect("admitted vendor client body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(
        client_variant_matches(opcode, &decoded),
        "dispatch variant matches vendor opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed vendor client body encodes"),
        body
    );
}

fn server_variant_matches(opcode: ServerOpcode, message: &ServerWorldMessage) -> bool {
    match opcode.value() {
        SmsgListInventory::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgListInventory(_))
        ),
        SmsgSellItem::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgSellItem(_))
        ),
        SmsgBuyItem::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgBuyItem(_))
        ),
        SmsgTrainerList::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgTrainerList(_))
        ),
        SmsgTrainerBuySucceeded::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgTrainerBuySucceeded(_))
        ),
        SmsgTrainerBuyFailed::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgTrainerBuyFailed(_))
        ),
        SmsgShowBank::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgShowBank(_))
        ),
        SmsgBuyBankSlotResult::OPCODE => matches!(
            message,
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgBuyBankSlotResult(_))
        ),
        _ => false,
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner literals must route through public server dispatch"
)]
fn assert_server_route(opcode: ServerOpcode, body: &[u8]) {
    let decoded = decode_server_body(opcode, body, &WorldDecodeLimits::new(1024), &context())
        .expect("admitted vendor server body decodes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(
        server_variant_matches(opcode, &decoded),
        "dispatch variant matches vendor opcode {opcode:?}"
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed vendor server body encodes"),
        body
    );
}

#[test]
fn client_vendor_requests_route_through_owner_codecs() {
    let cases = [
        (
            CmsgListInventory::OPCODE,
            include_str!("fixtures/spec_035/list-inventory-request.hex"),
        ),
        (
            CmsgSellItem::OPCODE,
            include_str!("fixtures/spec_035/sell-item-request.hex"),
        ),
        (
            CmsgBuyItem::OPCODE,
            include_str!("fixtures/spec_035/buy-item-request-raw-fields.hex"),
        ),
        (
            CmsgBuyItemInSlot::OPCODE,
            include_str!("fixtures/spec_035/buy-item-in-slot.hex"),
        ),
        (
            CmsgTrainerList::OPCODE,
            include_str!("fixtures/spec_035/trainer-list-request.hex"),
        ),
        (
            CmsgTrainerBuySpell::OPCODE,
            include_str!("fixtures/spec_035/trainer-buy-spell-request.hex"),
        ),
        (
            CmsgBankerActivate::OPCODE,
            include_str!("fixtures/spec_035/banker-activate.hex"),
        ),
        (
            CmsgBuyBankSlot::OPCODE,
            include_str!("fixtures/spec_035/buy-bank-slot.hex"),
        ),
        (
            CmsgAuctionSellItem::OPCODE,
            include_str!("fixtures/spec_035/auction-sell-two-items.hex"),
        ),
        (
            CmsgAutostoreBankItem::OPCODE,
            include_str!("fixtures/spec_035/autostore-bank-item.hex"),
        ),
        (
            CmsgAutobankItem::OPCODE,
            include_str!("fixtures/spec_035/autobank-item.hex"),
        ),
        (
            CmsgBuybackItem::OPCODE,
            include_str!("fixtures/spec_035/buyback-item-request.hex"),
        ),
        (
            CmsgRepairItem::OPCODE,
            include_str!("fixtures/spec_035/repair-item-request-raw-flag.hex"),
        ),
    ];
    for (opcode, text) in cases {
        assert_client_route(ClientOpcode::new(opcode), &fixture(text));
    }
}

#[test]
fn server_vendor_replies_route_through_owner_codecs() {
    let cases = [
        (
            SmsgListInventory::OPCODE,
            include_str!("fixtures/spec_035/list-inventory-empty-result.hex"),
        ),
        (
            SmsgListInventory::OPCODE,
            include_str!("fixtures/spec_035/list-inventory-two-items.hex"),
        ),
        (
            SmsgSellItem::OPCODE,
            include_str!("fixtures/spec_035/sell-item-response-raw-result.hex"),
        ),
        (
            SmsgBuyItem::OPCODE,
            include_str!("fixtures/spec_035/buy-item-success.hex"),
        ),
        (
            SmsgTrainerList::OPCODE,
            include_str!("fixtures/spec_035/trainer-list-empty.hex"),
        ),
        (
            SmsgTrainerList::OPCODE,
            include_str!("fixtures/spec_035/trainer-list-two-spells.hex"),
        ),
        (
            SmsgTrainerBuySucceeded::OPCODE,
            include_str!("fixtures/spec_035/trainer-buy-succeeded.hex"),
        ),
        (
            SmsgTrainerBuyFailed::OPCODE,
            include_str!("fixtures/spec_035/trainer-buy-failed.hex"),
        ),
        (
            SmsgShowBank::OPCODE,
            include_str!("fixtures/spec_035/show-bank.hex"),
        ),
        (
            SmsgBuyBankSlotResult::OPCODE,
            include_str!("fixtures/spec_035/buy-bank-slot-result-unknown.hex"),
        ),
    ];
    for (opcode, text) in cases {
        assert_server_route(ServerOpcode::new(opcode), &fixture(text));
    }
}

#[test]
fn vendor_children_leave_logout_siblings_at_owner_boundaries() {
    let limits = WorldDecodeLimits::new(1024);
    let decode_context = context();
    let cases = [
        (
            SmsgListInventory::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-vendor-list-empty-with-logout.hex"
            ),
        ),
        (
            SmsgListInventory::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-vendor-list-two-items-with-logout.hex"
            ),
        ),
        (
            SmsgSellItem::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-sell-item-with-logout.hex"),
        ),
        (
            SmsgBuyItem::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-buy-item-with-logout.hex"),
        ),
        (
            SmsgTrainerList::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-trainer-list-empty-with-logout.hex"
            ),
        ),
        (
            SmsgTrainerBuySucceeded::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-trainer-buy-succeeded-with-logout.hex"
            ),
        ),
        (
            SmsgTrainerBuyFailed::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-trainer-buy-failed-with-logout.hex"
            ),
        ),
        (
            SmsgShowBank::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-show-bank-with-logout.hex"),
        ),
        (
            SmsgBuyBankSlotResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-buy-bank-slot-result-with-logout.hex"
            ),
        ),
    ];
    for (opcode, text) in cases {
        let body = fixture(text);
        let decoded =
            SmsgMultiplePackets::decode_body_with_context(&body, &limits, &decode_context)
                .expect("typed vendor child leaves its sibling boundary");
        let children = decoded.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("vendor child exists").opcode(),
            ServerOpcode::new(opcode)
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}
