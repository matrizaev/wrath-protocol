//! SPEC-035 provisional SPEC-070 vendor message regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError};
use wrath_protocol::world::messages::vendor::{
    CmsgBuyItem, CmsgBuyItemInSlot, CmsgBuybackItem, CmsgListInventory, CmsgRepairItem,
    CmsgSellItem, SmsgBuyItem, SmsgListInventory, SmsgSellItem, VendorError, VendorItem,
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

fn is_truncated(error: &VendorError) -> bool {
    matches!(
        error,
        VendorError::Read(ReadError::Truncated { .. })
            | VendorError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_body_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, VendorError>) {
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
        Err(VendorError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn opcodes_match_native_directions() {
    assert_eq!(CmsgListInventory::OPCODE, 0x019E);
    assert_eq!(SmsgListInventory::OPCODE, 0x019F);
    assert_eq!(CmsgSellItem::OPCODE, 0x01A0);
    assert_eq!(SmsgSellItem::OPCODE, 0x01A1);
    assert_eq!(CmsgBuyItem::OPCODE, 0x01A2);
    assert_eq!(CmsgBuyItemInSlot::OPCODE, 0x01A3);
    assert_eq!(SmsgBuyItem::OPCODE, 0x01A4);
    assert_eq!(CmsgBuybackItem::OPCODE, 0x0290);
    assert_eq!(CmsgRepairItem::OPCODE, 0x02A8);
}

#[test]
fn fixed_vendor_message_literals_match_fields_and_boundaries() {
    let bytes = fixture(include_str!("fixtures/spec_035/list-inventory-request.hex"));
    let expected = CmsgListInventory {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
    };
    let decoded = CmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgListInventory::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/sell-item-request.hex"));
    let expected = CmsgSellItem {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        item_guid: Guid::new(0x1122_3344_5566_7788),
        count: 0xA1B2_C3D4,
    };
    let decoded = CmsgSellItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSellItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/sell-item-response-raw-result.hex"
    ));
    let expected = SmsgSellItem {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        item_guid: Guid::new(0x1122_3344_5566_7788),
        result: 0xFE,
    };
    let decoded = SmsgSellItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgSellItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/buy-item-request-raw-fields.hex"
    ));
    let expected = CmsgBuyItem {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        item_id: 0x1122_3344,
        slot: 0x5566_7788,
        amount: 0xA1B2_C3D4,
        unknown: 0xE7,
    };
    let decoded = CmsgBuyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuyItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buy-item-in-slot.hex"));
    let expected = CmsgBuyItemInSlot {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        item_id: 0x1122_3344,
        vendor_slot: 0x5566_7788,
        bag_guid: Guid::new(0x8877_6655_4433_2211),
        bag_slot: 0xA5,
        amount: 0xFFEE_DDCC,
    };
    let decoded = CmsgBuyItemInSlot::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuyItemInSlot::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buy-item-success.hex"));
    let expected = SmsgBuyItem {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        vendor_slot: 0x1122_3344,
        amount_for_sale: 0x5566_7788,
        amount_bought: 0x99AA_BBCC,
    };
    let decoded = SmsgBuyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgBuyItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buyback-item-request.hex"));
    let expected = CmsgBuybackItem {
        vendor_guid: Guid::new(0x0102_0304_0506_0708),
        slot: 0xFEDC_BA98,
    };
    let decoded = CmsgBuybackItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuybackItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/repair-item-request.hex"));
    let expected = CmsgRepairItem {
        npc_guid: Guid::new(0x0102_0304_0506_0708),
        item_guid: Guid::new(0x1122_3344_5566_7788),
        from_guild_bank: true,
    };
    let decoded = CmsgRepairItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgRepairItem::decode_body);
}

#[test]
fn vendor_inventory_literals_cover_empty_and_multiple_records() {
    let bytes = fixture(include_str!(
        "fixtures/spec_035/list-inventory-empty-result.hex"
    ));
    let expected =
        SmsgListInventory::new(Guid::new(0x1122_3344_5566_7788), Vec::new(), Some(0x7F)).unwrap();
    let decoded = SmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgListInventory::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/list-inventory-two-items.hex"
    ));
    let expected = SmsgListInventory::new(
        Guid::new(0x8877_6655_4433_2211),
        vec![
            VendorItem {
                slot: 0x0102_0304,
                item_id: 0xA1B2_C3D4,
                display_id: 0x1020_3040,
                availability: u32::MAX,
                price: 0x5566_7788,
                max_durability: 0x99AA_BBCC,
                buy_count: 0x0102_0305,
                extended_cost: 0xDEAD_BEEF,
            },
            VendorItem {
                slot: u32::MAX,
                item_id: 1,
                display_id: 0x2345_6789,
                availability: 0x8000_0000,
                price: 0,
                max_durability: u32::MAX,
                buy_count: 0,
                extended_cost: 0x0102_0304,
            },
        ],
        None,
    )
    .unwrap();
    let decoded = SmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgListInventory::decode_body);
    assert_eq!(decoded.items().len(), 2);
    assert_eq!(
        decoded.items().first().map(|item| item.availability),
        Some(u32::MAX)
    );
}

#[test]
fn vendor_inventory_count_and_conditional_shape_are_checked() {
    let max_count = SmsgListInventory::new(
        Guid::new(0),
        vec![
            VendorItem {
                slot: u32::MAX,
                item_id: u32::MAX,
                display_id: u32::MAX,
                availability: u32::MAX,
                price: u32::MAX,
                max_durability: u32::MAX,
                buy_count: u32::MAX,
                extended_cost: u32::MAX,
            };
            255
        ],
        None,
    )
    .unwrap();
    let bytes = max_count.encode_body().unwrap();
    assert_eq!(bytes.len(), 8 + 1 + 255 * 32);
    assert_eq!(SmsgListInventory::decode_body(&bytes).unwrap(), max_count);

    let too_many = vec![
        VendorItem {
            slot: 0,
            item_id: 0,
            display_id: 0,
            availability: 0,
            price: 0,
            max_durability: 0,
            buy_count: 0,
            extended_cost: 0,
        };
        256
    ];
    assert!(matches!(
        SmsgListInventory::new(Guid::new(0), too_many, None),
        Err(VendorError::CountTooLarge {
            count: 256,
            maximum: u8::MAX
        })
    ));
    assert!(matches!(
        SmsgListInventory::new(Guid::new(0), Vec::new(), None),
        Err(VendorError::EmptyResultPresence {
            item_count: 0,
            present: false
        })
    ));
    assert!(matches!(
        SmsgListInventory::new(
            Guid::new(0),
            vec![VendorItem {
                slot: 0,
                item_id: 0,
                display_id: 0,
                availability: 0,
                price: 0,
                max_durability: 0,
                buy_count: 0,
                extended_cost: 0,
            }],
            Some(0)
        ),
        Err(VendorError::EmptyResultPresence {
            item_count: 1,
            present: true
        })
    ));

    let truncated_counted_list = fixture(
        "11 22 33 44 55 66 77 88 02 04 03 02 01 d4 c3 b2 a1 40 30 20 10 ff ff ff ff 88 77 66 55 cc bb aa 99 05 03 02 01 ef be ad de",
    );
    assert!(
        SmsgListInventory::decode_body(&truncated_counted_list)
            .is_err_and(|error| is_truncated(&error))
    );
}

#[test]
fn repair_boolean_rejects_noncanonical_octets() {
    let mut bytes = fixture(include_str!("fixtures/spec_035/repair-item-request.hex"));
    if let Some(last) = bytes.last_mut() {
        *last = 2;
    }
    assert!(matches!(
        CmsgRepairItem::decode_body(&bytes),
        Err(VendorError::InvalidBoolean {
            field: "from_guild_bank",
            value: 2
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_vendor_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..128)) {
        if let Ok(value) = CmsgListInventory::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgListInventory::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(value) = CmsgSellItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgSellItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgBuyItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgBuyItemInSlot::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgBuyItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgBuybackItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgRepairItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
