//! SPEC-034 provisional SPEC-070 inventory and item message regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError};
use wrath_protocol::world::messages::inventory::{
    CmsgAutoEquipItem, CmsgAutoEquipItemSlot, CmsgAutoStoreBagItem, CmsgDestroyItem, CmsgSplitItem,
    CmsgSwapInvItem, CmsgSwapItem, InventoryError, InventoryFailureDetails, InventoryFailureExtra,
    SmsgBuyFailed, SmsgInventoryChangeFailure, SmsgInventoryChangeFailureFields,
    SmsgItemPushResult,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_truncated(error: &InventoryError) -> bool {
    matches!(
        error,
        InventoryError::Read(ReadError::Truncated { .. })
            | InventoryError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_body_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, InventoryError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(InventoryError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn opcodes_match_each_native_direction() {
    assert_eq!(CmsgAutoEquipItem::OPCODE, 0x010A);
    assert_eq!(CmsgAutoStoreBagItem::OPCODE, 0x010B);
    assert_eq!(CmsgSwapItem::OPCODE, 0x010C);
    assert_eq!(CmsgSwapInvItem::OPCODE, 0x010D);
    assert_eq!(CmsgSplitItem::OPCODE, 0x010E);
    assert_eq!(CmsgAutoEquipItemSlot::OPCODE, 0x010F);
    assert_eq!(CmsgDestroyItem::OPCODE, 0x0111);
    assert_eq!(SmsgInventoryChangeFailure::OPCODE, 0x0112);
    assert_eq!(SmsgItemPushResult::OPCODE, 0x0166);
    assert_eq!(SmsgBuyFailed::OPCODE, 0x01A5);
}

#[test]
fn item_action_literals_match_fields_lengths_and_complete_boundaries() {
    let bytes = fixture(include_str!("fixtures/spec_034/autoequip-item.hex"));
    let expected = CmsgAutoEquipItem {
        source_bag: 0xFF,
        source_slot: 0x18,
    };
    let decoded = CmsgAutoEquipItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoEquipItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/autostore-bag-item.hex"));
    let expected = CmsgAutoStoreBagItem {
        source_bag: 0xFE,
        source_slot: 0x81,
        destination_bag: 0x02,
    };
    let decoded = CmsgAutoStoreBagItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoStoreBagItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/swap-item.hex"));
    let expected = CmsgSwapItem {
        destination_bag: 1,
        destination_slot: 2,
        source_bag: 3,
        source_slot: 4,
    };
    let decoded = CmsgSwapItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSwapItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/swap-inventory-item.hex"));
    let expected = CmsgSwapInvItem {
        destination_slot: 0xFF,
        source_slot: 0x80,
    };
    let decoded = CmsgSwapInvItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSwapInvItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/split-item-u32-count.hex"));
    let expected = CmsgSplitItem {
        source_bag: 0xFE,
        source_slot: 0x81,
        destination_bag: 2,
        destination_slot: 3,
        amount: 0x1234_5678,
    };
    let decoded = CmsgSplitItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSplitItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/autoequip-item-slot-full-guid.hex"
    ));
    let expected = CmsgAutoEquipItemSlot {
        item_guid: Guid::new(0x8000_0000_0000_0001),
        destination_slot: 0xFD,
    };
    let decoded = CmsgAutoEquipItemSlot::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoEquipItemSlot::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/destroy-item-six-octets.hex"
    ));
    let expected = CmsgDestroyItem {
        bag: 0x10,
        slot: 0x20,
        amount: 0x30,
        unknown1: 0x40,
        unknown2: 0x50,
        unknown3: 0x60,
    };
    let decoded = CmsgDestroyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgDestroyItem::decode_body);
}

#[test]
fn server_item_notifications_preserve_raw_values() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-push-result-raw-enums.hex"
    ));
    let expected = SmsgItemPushResult {
        player_guid: Guid::new(0x8000_0000_0000_0001),
        source: 0x8000_0001,
        creation_type: 0xFEDC_BA98,
        alert_chat: 0x0102_0304,
        bag_slot: 0xFD,
        item_slot: u32::MAX,
        item_id: 0x1122_3344,
        item_suffix_factor: 0x5566_7788,
        item_random_property_id: 0x99AA_BBCC,
        item_count: 0x0102_0304,
        item_count_in_inventory: 0xAABB_CCDD,
    };
    let decoded = SmsgItemPushResult::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemPushResult::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/buy-failed-raw-result.hex"));
    let expected = SmsgBuyFailed {
        vendor_guid: Guid::new(0x8000_0000_0000_0001),
        item_id: 0x1122_3344,
        result: 0xFE,
    };
    let decoded = SmsgBuyFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgBuyFailed::decode_body);
}

fn inventory_failure_fields(
    result: u8,
    extra: InventoryFailureExtra,
) -> SmsgInventoryChangeFailureFields {
    let details = if result == 0 {
        None
    } else {
        Some(InventoryFailureDetails {
            item1: Guid::new(0x8000_0000_0000_0001),
            item2: Guid::new(0x0102_0304_0506_0708),
            bag_type_subclass: 0xFD,
            extra,
        })
    };
    SmsgInventoryChangeFailureFields { result, details }
}

#[test]
fn inventory_failure_literals_cover_all_native_result_tails() {
    let cases = [
        (
            "success has no details",
            include_str!("fixtures/spec_034/inventory-failure-success.hex"),
            0,
            InventoryFailureExtra::None,
        ),
        (
            "unknown nonzero result has base details only",
            include_str!("fixtures/spec_034/inventory-failure-unknown-result.hex"),
            0xFE,
            InventoryFailureExtra::None,
        ),
        (
            "cant equip level tail",
            include_str!("fixtures/spec_034/inventory-failure-required-level.hex"),
            1,
            InventoryFailureExtra::RequiredLevel(0xAABB_CCDD),
        ),
        (
            "purchase level tail",
            include_str!("fixtures/spec_034/inventory-failure-purchase-level.hex"),
            87,
            InventoryFailureExtra::RequiredLevel(0x0102_0304),
        ),
        (
            "bind confirmation tail",
            include_str!("fixtures/spec_034/inventory-failure-bind-confirm.hex"),
            81,
            InventoryFailureExtra::AutoEquipBindConfirm {
                first_item: Guid::new(0xFEDC_BA98_7654_3210),
                slot: 0x1122_3344,
                second_item: Guid::new(0x0F1E_2D3C_4B5A_6978),
            },
        ),
        (
            "limit category count tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-count.hex"),
            84,
            InventoryFailureExtra::LimitCategory(0xAABB_CCDD),
        ),
        (
            "limit category socketed tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-socketed.hex"),
            85,
            InventoryFailureExtra::LimitCategory(0x0102_0304),
        ),
        (
            "limit category equipped tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-equipped.hex"),
            89,
            InventoryFailureExtra::LimitCategory(0x8000_0000),
        ),
    ];
    for (label, literal, result, extra) in cases {
        let bytes = fixture(literal);
        let expected =
            SmsgInventoryChangeFailure::try_new(inventory_failure_fields(result, extra)).unwrap();
        let decoded = SmsgInventoryChangeFailure::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_body_boundaries(&bytes, SmsgInventoryChangeFailure::decode_body);
    }
}

#[test]
fn inventory_failure_constructor_rejects_selector_mismatches() {
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(SmsgInventoryChangeFailureFields {
            result: 0,
            details: Some(InventoryFailureDetails {
                item1: Guid::new(0),
                item2: Guid::new(0),
                bag_type_subclass: 0,
                extra: InventoryFailureExtra::None,
            }),
        }),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "nonzero-result base fields",
            ..
        })
    ));
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(inventory_failure_fields(
            1,
            InventoryFailureExtra::None,
        )),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "required-level word",
            expected: true,
            present: false,
            ..
        })
    ));
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(inventory_failure_fields(
            0xFE,
            InventoryFailureExtra::RequiredLevel(1),
        )),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "no result-specific tail",
            ..
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_inventory_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..128)) {
        if let Ok(value) = SmsgInventoryChangeFailure::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgInventoryChangeFailure::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemPushResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemPushResult::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgBuyFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgBuyFailed::decode_body(&encoded).unwrap(), value);
        }
    }
}
