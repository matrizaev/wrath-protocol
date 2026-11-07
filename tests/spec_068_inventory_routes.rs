//! SPEC-068 dispatch coverage for admitted SPEC-034 inventory routes.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::inventory::{
    CmsgAutoEquipItem, CmsgAutoEquipItemSlot, CmsgAutoStoreBagItem, CmsgAutoStoreGroundItem,
    CmsgDestroyItem, CmsgEquipmentSetSave, CmsgEquipmentSetUse, CmsgInspect, CmsgItemRefund,
    CmsgItemRefundInfo, CmsgOpenItem, CmsgReadItem, CmsgSetAmmo, CmsgSocketGems, CmsgSplitItem,
    CmsgSwapInvItem, CmsgSwapItem, CmsgToggleCloak, CmsgToggleHelm, CmsgUseItem, CmsgWrapItem,
    SmsgBuyFailed, SmsgEquipmentSetList, SmsgEquipmentSetSaved, SmsgEquipmentSetUseResult,
    SmsgInventoryChangeFailure, SmsgItemCooldown, SmsgItemEnchantTimeUpdate, SmsgItemPushResult,
    SmsgItemRefundInfoResponse, SmsgItemRefundResult, SmsgItemTimeUpdate, SmsgOpenContainer,
    SmsgReadItemFailed, SmsgReadItemOk, SmsgSocketGemsResult,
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

fn server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner fixtures must pass public dispatch and encode exactly"
)]
fn assert_client_route(opcode: ClientOpcode, body: &[u8], expected: &ClientWorldMessage) {
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(1024))
        .expect("admitted client inventory message resolves and decodes");
    assert_eq!(&decoded, expected);
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("owner body encodes through typed dispatch"),
        body
    );
}

#[expect(
    clippy::expect_used,
    reason = "checked-in owner fixtures must pass public dispatch and encode exactly"
)]
fn assert_server_route(opcode: ServerOpcode, body: &[u8], expected: ServerWorldPayload) {
    let decoded = decode_server_body(
        opcode,
        body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("admitted server inventory message resolves and decodes");
    assert_eq!(decoded, ServerWorldMessage::Payload(expected));
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("owner body encodes through typed dispatch"),
        body
    );
}

#[test]
fn client_item_use_and_page_requests_use_owner_codecs() {
    let body = fixture(include_str!("fixtures/spec_034/use-base.hex"));
    assert_client_route(
        ClientOpcode::new(CmsgUseItem::OPCODE),
        &body,
        &ClientWorldMessage::UseItem(
            CmsgUseItem::decode_body(&body).expect("native item-use fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_034/open-item-raw-bag-slot.hex"));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgOpenItem::OPCODE)),
        &body,
        &ClientWorldMessage::OpenItem(
            CmsgOpenItem::decode_body(&body).expect("open-item fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_034/read-item-raw-bag-slot.hex"));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgReadItem::OPCODE)),
        &body,
        &ClientWorldMessage::ReadItem(
            CmsgReadItem::decode_body(&body).expect("read-item fixture is valid"),
        ),
    );
}

#[test]
fn client_inventory_transfer_and_slot_routes_use_owner_codecs() {
    let cases = [
        (
            CmsgAutoStoreGroundItem::OPCODE,
            include_str!("fixtures/spec_034/autostore-ground-item-full-guid.hex"),
        ),
        (
            CmsgAutoEquipItem::OPCODE,
            include_str!("fixtures/spec_034/autoequip-item.hex"),
        ),
        (
            CmsgAutoStoreBagItem::OPCODE,
            include_str!("fixtures/spec_034/autostore-bag-item.hex"),
        ),
        (
            CmsgSwapItem::OPCODE,
            include_str!("fixtures/spec_034/swap-item.hex"),
        ),
        (
            CmsgSwapInvItem::OPCODE,
            include_str!("fixtures/spec_034/swap-inventory-item.hex"),
        ),
        (
            CmsgSplitItem::OPCODE,
            include_str!("fixtures/spec_034/split-item-u32-count.hex"),
        ),
        (
            CmsgAutoEquipItemSlot::OPCODE,
            include_str!("fixtures/spec_034/autoequip-item-slot-full-guid.hex"),
        ),
        (
            CmsgDestroyItem::OPCODE,
            include_str!("fixtures/spec_034/destroy-item-six-octets.hex"),
        ),
        (
            CmsgInspect::OPCODE,
            include_str!("fixtures/spec_034/inspect-full-guid.hex"),
        ),
    ];
    let decoded = [
        ClientWorldMessage::AutoStoreGroundItem(
            CmsgAutoStoreGroundItem::decode_body(&fixture(cases[0].1))
                .expect("ground-item fixture is valid"),
        ),
        ClientWorldMessage::AutoEquipItem(
            CmsgAutoEquipItem::decode_body(&fixture(cases[1].1))
                .expect("auto-equip fixture is valid"),
        ),
        ClientWorldMessage::AutoStoreBagItem(
            CmsgAutoStoreBagItem::decode_body(&fixture(cases[2].1))
                .expect("bag-item fixture is valid"),
        ),
        ClientWorldMessage::SwapItem(
            CmsgSwapItem::decode_body(&fixture(cases[3].1)).expect("swap fixture is valid"),
        ),
        ClientWorldMessage::SwapInvItem(
            CmsgSwapInvItem::decode_body(&fixture(cases[4].1))
                .expect("inventory-swap fixture is valid"),
        ),
        ClientWorldMessage::SplitItem(
            CmsgSplitItem::decode_body(&fixture(cases[5].1)).expect("split fixture is valid"),
        ),
        ClientWorldMessage::AutoEquipItemSlot(
            CmsgAutoEquipItemSlot::decode_body(&fixture(cases[6].1))
                .expect("equip-slot fixture is valid"),
        ),
        ClientWorldMessage::DestroyItem(
            CmsgDestroyItem::decode_body(&fixture(cases[7].1))
                .expect("destroy-item fixture is valid"),
        ),
        ClientWorldMessage::Inspect(
            CmsgInspect::decode_body(&fixture(cases[8].1)).expect("inspect fixture is valid"),
        ),
    ];
    for ((opcode, text), expected) in cases.into_iter().zip(decoded) {
        let body = fixture(text);
        assert_client_route(ClientOpcode::new(u32::from(opcode)), &body, &expected);
    }
}

#[test]
fn client_item_metadata_and_visibility_routes_use_owner_codecs() {
    let cases = [
        (
            CmsgSetAmmo::OPCODE,
            include_str!("fixtures/spec_034/set-ammo-raw-item-id.hex"),
        ),
        (
            CmsgSocketGems::OPCODE,
            include_str!("fixtures/spec_034/socket-gems-full-guid-array.hex"),
        ),
        (
            CmsgWrapItem::OPCODE,
            include_str!("fixtures/spec_034/wrap-item-four-raw-octets.hex"),
        ),
        (
            CmsgToggleHelm::OPCODE,
            include_str!("fixtures/spec_034/toggle-helm-show.hex"),
        ),
        (
            CmsgToggleCloak::OPCODE,
            include_str!("fixtures/spec_034/toggle-cloak-show.hex"),
        ),
    ];
    let decoded = [
        ClientWorldMessage::SetAmmo(
            CmsgSetAmmo::decode_body(&fixture(cases[0].1)).expect("ammo fixture is valid"),
        ),
        ClientWorldMessage::SocketGems(
            CmsgSocketGems::decode_body(&fixture(cases[1].1))
                .expect("socket-gems fixture is valid"),
        ),
        ClientWorldMessage::WrapItem(
            CmsgWrapItem::decode_body(&fixture(cases[2].1)).expect("wrap-item fixture is valid"),
        ),
        ClientWorldMessage::ToggleHelm(
            CmsgToggleHelm::decode_body(&fixture(cases[3].1)).expect("helm fixture is valid"),
        ),
        ClientWorldMessage::ToggleCloak(
            CmsgToggleCloak::decode_body(&fixture(cases[4].1)).expect("cloak fixture is valid"),
        ),
    ];
    for ((opcode, text), expected) in cases.into_iter().zip(decoded) {
        let body = fixture(text);
        assert_client_route(ClientOpcode::new(u32::from(opcode)), &body, &expected);
    }
}

#[test]
fn client_refund_and_equipment_set_requests_use_owner_codecs() {
    let body = fixture(include_str!(
        "fixtures/spec_034/item-refund-info-request-full-guid.hex"
    ));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgItemRefundInfo::OPCODE)),
        &body,
        &ClientWorldMessage::ItemRefundInfo(
            CmsgItemRefundInfo::decode_body(&body).expect("refund-info fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/item-refund-request-full-guid.hex"
    ));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgItemRefund::OPCODE)),
        &body,
        &ClientWorldMessage::ItemRefund(
            CmsgItemRefund::decode_body(&body).expect("refund fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/equipment-set-save-packed-fields.hex"
    ));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgEquipmentSetSave::OPCODE)),
        &body,
        &ClientWorldMessage::EquipmentSetSave(
            CmsgEquipmentSetSave::decode_body(&body).expect("equipment-set-save fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/equipment-set-use-packed-records.hex"
    ));
    assert_client_route(
        ClientOpcode::new(u32::from(CmsgEquipmentSetUse::OPCODE)),
        &body,
        &ClientWorldMessage::EquipmentSetUse(
            CmsgEquipmentSetUse::decode_body(&body).expect("equipment-set-use fixture is valid"),
        ),
    );
}

#[test]
fn fixed_server_item_replies_use_owner_codecs() {
    let body = fixture(include_str!("fixtures/spec_034/read-item-ok-full-guid.hex"));
    assert_server_route(
        ServerOpcode::new(SmsgReadItemOk::OPCODE),
        &body,
        ServerWorldPayload::SmsgReadItemOk(
            SmsgReadItemOk::decode_body(&body).expect("read-item-ok fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/read-item-failed-full-guid.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgReadItemFailed::OPCODE),
        &body,
        ServerWorldPayload::SmsgReadItemFailed(
            SmsgReadItemFailed::decode_body(&body).expect("read-item-failed fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/item-cooldown-full-guid-spell.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgItemCooldown::OPCODE),
        &body,
        ServerWorldPayload::SmsgItemCooldown(
            SmsgItemCooldown::decode_body(&body).expect("item-cooldown fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/inventory-failure-success.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgInventoryChangeFailure::OPCODE),
        &body,
        ServerWorldPayload::SmsgInventoryChangeFailure(
            SmsgInventoryChangeFailure::decode_body(&body)
                .expect("inventory-failure fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/open-container-full-guid.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgOpenContainer::OPCODE),
        &body,
        ServerWorldPayload::SmsgOpenContainer(
            SmsgOpenContainer::decode_body(&body).expect("open-container fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/equipment-set-saved-packed-guid.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgEquipmentSetSaved::OPCODE),
        &body,
        ServerWorldPayload::SmsgEquipmentSetSaved(
            SmsgEquipmentSetSaved::decode_body(&body)
                .expect("equipment-set-saved fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/item-push-result-raw-enums.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgItemPushResult::OPCODE),
        &body,
        ServerWorldPayload::SmsgItemPushResult(
            SmsgItemPushResult::decode_body(&body).expect("item-push fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_034/buy-failed-raw-result.hex"));
    assert_server_route(
        ServerOpcode::new(SmsgBuyFailed::OPCODE),
        &body,
        ServerWorldPayload::SmsgBuyFailed(
            SmsgBuyFailed::decode_body(&body).expect("buy-failed fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/item-time-update-full-guid-duration.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgItemTimeUpdate::OPCODE),
        &body,
        ServerWorldPayload::SmsgItemTimeUpdate(
            SmsgItemTimeUpdate::decode_body(&body).expect("item-time fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/enchant-time-update-full-layout.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgItemEnchantTimeUpdate::OPCODE),
        &body,
        ServerWorldPayload::SmsgItemEnchantTimeUpdate(
            SmsgItemEnchantTimeUpdate::decode_body(&body).expect("enchant-time fixture is valid"),
        ),
    );
}

#[test]
fn server_refund_and_equipment_messages_use_owner_codecs() {
    let body = fixture(include_str!(
        "fixtures/spec_034/item-refund-info-response-full-layout.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgItemRefundInfoResponse::OPCODE),
        &body,
        ServerWorldPayload::SmsgItemRefundInfoResponse(
            SmsgItemRefundInfoResponse::decode_body(&body)
                .expect("refund-info-response fixture is valid"),
        ),
    );

    for text in [
        include_str!("fixtures/spec_034/item-refund-result-failure-code-10-u32.hex"),
        include_str!("fixtures/spec_034/item-refund-result-success-full-tail.hex"),
    ] {
        let body = fixture(text);
        assert_server_route(
            ServerOpcode::new(SmsgItemRefundResult::OPCODE),
            &body,
            ServerWorldPayload::SmsgItemRefundResult(
                SmsgItemRefundResult::decode_body(&body).expect("refund-result fixture is valid"),
            ),
        );
    }

    let body = fixture(include_str!(
        "fixtures/spec_034/equipment-set-list-packed-record.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgEquipmentSetList::OPCODE),
        &body,
        ServerWorldPayload::SmsgEquipmentSetList(
            SmsgEquipmentSetList::decode_body(&body).expect("equipment-set-list fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/equipment-set-use-result-unknown-u8.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgEquipmentSetUseResult::OPCODE),
        &body,
        ServerWorldPayload::SmsgEquipmentSetUseResult(
            SmsgEquipmentSetUseResult::decode_body(&body)
                .expect("equipment-set-use-result fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_034/socket-gems-result-four-enchantments.hex"
    ));
    assert_server_route(
        ServerOpcode::new(SmsgSocketGemsResult::OPCODE),
        &body,
        ServerWorldPayload::SmsgSocketGemsResult(
            SmsgSocketGemsResult::decode_body(&body).expect("socket-gems-result fixture is valid"),
        ),
    );
}

#[test]
fn fixed_server_item_children_leave_logout_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();
    let cases = [
        (
            SmsgReadItemOk::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-read-item-ok-with-logout.hex"),
        ),
        (
            SmsgReadItemFailed::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-read-item-failed-with-logout.hex"
            ),
        ),
        (
            SmsgItemCooldown::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-item-cooldown-with-logout.hex"),
        ),
        (
            SmsgInventoryChangeFailure::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-inventory-failure-success-with-logout.hex"
            ),
        ),
        (
            SmsgOpenContainer::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-open-container-with-logout.hex"),
        ),
        (
            SmsgEquipmentSetSaved::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-equipment-set-saved-with-logout.hex"
            ),
        ),
        (
            SmsgItemPushResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-item-push-result-with-logout.hex"
            ),
        ),
        (
            SmsgBuyFailed::OPCODE,
            include_str!("fixtures/spec_068/smsg-multiple-packets-buy-failed-with-logout.hex"),
        ),
        (
            SmsgItemTimeUpdate::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-item-time-update-with-logout.hex"
            ),
        ),
        (
            SmsgItemEnchantTimeUpdate::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-item-enchant-time-update-with-logout.hex"
            ),
        ),
    ];

    for (opcode, fixture_text) in cases {
        let body = fixture(fixture_text);
        let decoded = SmsgMultiplePackets::decode_body_with_context(&body, &limits, &context)
            .expect("inventory child leaves compound sibling");
        let children = decoded.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("inventory child exists").opcode(),
            ServerOpcode::new(opcode)
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}

#[test]
fn server_refund_and_socket_children_leave_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();
    let cases = [
        (
            SmsgItemRefundInfoResponse::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-refund-info-response-with-logout.hex"
            ),
        ),
        (
            SmsgItemRefundResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-refund-result-failure-with-logout.hex"
            ),
        ),
        (
            SmsgItemRefundResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-refund-result-success-with-logout.hex"
            ),
        ),
        (
            SmsgEquipmentSetList::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-equipment-set-list-empty-with-logout.hex"
            ),
        ),
        (
            SmsgEquipmentSetList::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-equipment-set-list-record-with-logout.hex"
            ),
        ),
        (
            SmsgEquipmentSetUseResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-equipment-set-use-result-with-logout.hex"
            ),
        ),
        (
            SmsgSocketGemsResult::OPCODE,
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-socket-gems-result-with-logout.hex"
            ),
        ),
    ];

    for (opcode, fixture_text) in cases {
        let body = fixture(fixture_text);
        let decoded = SmsgMultiplePackets::decode_body_with_context(&body, &limits, &context)
            .expect("fixed inventory child leaves its compound sibling");
        let children = decoded.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        let item_child = children.first().expect("item child exists");
        assert_eq!(item_child.opcode(), ServerOpcode::new(opcode));
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}
