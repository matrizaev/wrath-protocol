//! SPEC-035 vendor, bank, trainer, and auction wire regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError, WireCString};
use wrath_protocol::world::messages::vendor::{
    AuctionItem, CmsgAuctionSellItem, CmsgAutobankItem, CmsgAutostoreBankItem, CmsgBankerActivate,
    CmsgBuyBankSlot, CmsgBuyItem, CmsgBuyItemInSlot, CmsgBuybackItem, CmsgListInventory,
    CmsgRepairItem, CmsgSellItem, CmsgTrainerBuySpell, CmsgTrainerList, SmsgBuyBankSlotResult,
    SmsgBuyItem, SmsgListInventory, SmsgSellItem, SmsgShowBank, SmsgTrainerBuyFailed,
    SmsgTrainerBuySucceeded, SmsgTrainerList, TrainerSpell, TrainerSpellFields, VendorError,
    VendorInventoryContents, VendorItem, VendorItemFields,
};
use wrath_protocol::world::opcode::{CodecStatus, EvidenceStatus, opcode_info};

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
fn assert_string_body_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, VendorError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(decode(prefix).is_err(), "prefix {end}");
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(VendorError::Read(ReadError::TrailingBytes { .. }))
    ));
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
    assert_eq!(CmsgTrainerList::OPCODE, 0x01B0);
    assert_eq!(SmsgTrainerList::OPCODE, 0x01B1);
    assert_eq!(CmsgTrainerBuySpell::OPCODE, 0x01B2);
    assert_eq!(SmsgTrainerBuySucceeded::OPCODE, 0x01B3);
    assert_eq!(SmsgTrainerBuyFailed::OPCODE, 0x01B4);
    assert_eq!(CmsgBankerActivate::OPCODE, 0x01B7);
    assert_eq!(SmsgShowBank::OPCODE, 0x01B8);
    assert_eq!(CmsgBuyBankSlot::OPCODE, 0x01B9);
    assert_eq!(SmsgBuyBankSlotResult::OPCODE, 0x01BA);
    assert_eq!(CmsgAuctionSellItem::OPCODE, 0x0256);
    assert_eq!(CmsgAutostoreBankItem::OPCODE, 0x0282);
    assert_eq!(CmsgAutobankItem::OPCODE, 0x0283);

    let client_opcodes: [u32; 13] = [
        CmsgListInventory::OPCODE,
        CmsgSellItem::OPCODE,
        CmsgBuyItem::OPCODE,
        CmsgBuyItemInSlot::OPCODE,
        CmsgTrainerList::OPCODE,
        CmsgTrainerBuySpell::OPCODE,
        CmsgBankerActivate::OPCODE,
        CmsgBuyBankSlot::OPCODE,
        CmsgAuctionSellItem::OPCODE,
        CmsgAutostoreBankItem::OPCODE,
        CmsgAutobankItem::OPCODE,
        CmsgBuybackItem::OPCODE,
        CmsgRepairItem::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x019E, 0x01A0, 0x01A2, 0x01A3, 0x01B0, 0x01B2, 0x01B7, 0x01B9, 0x0256, 0x0282, 0x0283,
            0x0290, 0x02A8,
        ]
    );
    let server_opcodes: [u16; 8] = [
        SmsgListInventory::OPCODE,
        SmsgSellItem::OPCODE,
        SmsgBuyItem::OPCODE,
        SmsgTrainerList::OPCODE,
        SmsgTrainerBuySucceeded::OPCODE,
        SmsgTrainerBuyFailed::OPCODE,
        SmsgShowBank::OPCODE,
        SmsgBuyBankSlotResult::OPCODE,
    ];
    assert_eq!(
        server_opcodes,
        [
            0x019F, 0x01A1, 0x01A4, 0x01B1, 0x01B3, 0x01B4, 0x01B8, 0x01BA
        ]
    );
}

#[test]
fn fixed_vendor_message_literals_match_fields_and_boundaries() {
    let bytes = fixture(include_str!("fixtures/spec_035/list-inventory-request.hex"));
    let expected = CmsgListInventory::new(Guid::new(0x0102_0304_0506_0708));
    let decoded = CmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgListInventory::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/sell-item-request.hex"));
    let expected = CmsgSellItem::new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x1122_3344_5566_7788),
        0xA1B2_C3D4,
    );
    let decoded = CmsgSellItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSellItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/sell-item-response-raw-result.hex"
    ));
    let expected = SmsgSellItem::new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
    );
    let decoded = SmsgSellItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgSellItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/buy-item-request-raw-fields.hex"
    ));
    let expected = CmsgBuyItem::new(
        Guid::new(0x0102_0304_0506_0708),
        0x1122_3344,
        0x5566_7788,
        0xA1B2_C3D4,
        0xE7,
    );
    let decoded = CmsgBuyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuyItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buy-item-in-slot.hex"));
    let expected = CmsgBuyItemInSlot::new(
        Guid::new(0x0102_0304_0506_0708),
        0x1122_3344,
        0x5566_7788,
        Guid::new(0x8877_6655_4433_2211),
        0xA5,
        0xFFEE_DDCC,
    );
    let decoded = CmsgBuyItemInSlot::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuyItemInSlot::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buy-item-success.hex"));
    let expected = SmsgBuyItem::new(
        Guid::new(0x0102_0304_0506_0708),
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
    );
    let decoded = SmsgBuyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgBuyItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/buyback-item-request.hex"));
    let expected = CmsgBuybackItem::new(Guid::new(0x0102_0304_0506_0708), 0xFEDC_BA98);
    let decoded = CmsgBuybackItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgBuybackItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/repair-item-request.hex"));
    let expected = CmsgRepairItem::new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x1122_3344_5566_7788),
        1,
    );
    let decoded = CmsgRepairItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgRepairItem::decode_body);
}

#[test]
fn vendor_inventory_explicit_layout_variants_match_empty_and_item_literals() {
    let bytes = fixture(include_str!(
        "fixtures/spec_035/list-inventory-empty-result.hex"
    ));
    let expected = SmsgListInventory::try_new(
        Guid::new(0x1122_3344_5566_7788),
        VendorInventoryContents::Empty { result: 0x7F },
    )
    .unwrap();
    let decoded = SmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(
        decoded.contents(),
        &VendorInventoryContents::Empty { result: 0x7F }
    );
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgListInventory::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/list-inventory-two-items.hex"
    ));
    let expected = SmsgListInventory::try_new(
        Guid::new(0x8877_6655_4433_2211),
        VendorInventoryContents::Items(vec![
            VendorItem::from(VendorItemFields {
                slot: 0x0102_0304,
                item_id: 0xA1B2_C3D4,
                display_id: 0x1020_3040,
                availability: u32::MAX,
                price: 0x5566_7788,
                max_durability: 0x99AA_BBCC,
                buy_count: 0x0102_0305,
                extended_cost: 0xDEAD_BEEF,
            }),
            VendorItem::from(VendorItemFields {
                slot: u32::MAX,
                item_id: 1,
                display_id: 0x2345_6789,
                availability: 0x8000_0000,
                price: 0,
                max_durability: u32::MAX,
                buy_count: 0,
                extended_cost: 0x0102_0304,
            }),
        ]),
    )
    .unwrap();
    let decoded = SmsgListInventory::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgListInventory::decode_body);
    assert!(matches!(
        decoded.contents(),
        VendorInventoryContents::Items(items)
            if items.len() == 2 && items.first().map(VendorItem::availability) == Some(u32::MAX)
    ));
}

#[test]
fn vendor_inventory_native_maximum_count_is_accepted() {
    let maximum_count = SmsgListInventory::try_new(
        Guid::new(0x8877_6655_4433_2211),
        VendorInventoryContents::Items(
            (1..=150_u32)
                .map(|slot| {
                    VendorItem::from(VendorItemFields {
                        slot,
                        item_id: 0xA1B2_C3D4,
                        display_id: 0x1020_3040,
                        availability: u32::MAX,
                        price: 0x5566_7788,
                        max_durability: 0x99AA_BBCC,
                        buy_count: 0x0102_0305,
                        extended_cost: 0xDEAD_BEEF,
                    })
                })
                .collect(),
        ),
    )
    .unwrap();
    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_035/list-inventory-150-items.hex"
    ));
    let decoded = SmsgListInventory::decode_body(&maximum_bytes).unwrap();
    assert_eq!(decoded, maximum_count);
    assert_eq!(maximum_count.encoded_body_len().unwrap(), 4_809);
    assert_eq!(maximum_count.encode_body().unwrap(), maximum_bytes);
    assert_body_boundaries(&maximum_bytes, SmsgListInventory::decode_body);
    assert!(matches!(
        decoded.contents(),
        VendorInventoryContents::Items(items)
            if items.first().map(VendorItem::slot) == Some(1)
                && items.last().map(VendorItem::slot) == Some(150)
    ));
}

#[test]
fn vendor_inventory_try_new_rejects_empty_items_and_over_native_count() {
    let too_many = vec![
        VendorItem::from(VendorItemFields {
            slot: 0,
            item_id: 0,
            display_id: 0,
            availability: 0,
            price: 0,
            max_durability: 0,
            buy_count: 0,
            extended_cost: 0,
        });
        151
    ];
    assert!(matches!(
        SmsgListInventory::try_new(Guid::new(0), VendorInventoryContents::Items(too_many)),
        Err(VendorError::CountTooLarge {
            count: 151,
            maximum: 150
        })
    ));
    let over_limit_wire = fixture(include_str!(
        "fixtures/spec_035/list-inventory-151-count.hex"
    ));
    assert!(matches!(
        SmsgListInventory::decode_body(&over_limit_wire),
        Err(VendorError::CountTooLarge {
            count: 151,
            maximum: 150
        })
    ));

    let unrepresentable_count = vec![
        VendorItem::from(VendorItemFields {
            slot: 0,
            item_id: 0,
            display_id: 0,
            availability: 0,
            price: 0,
            max_durability: 0,
            buy_count: 0,
            extended_cost: 0,
        });
        256
    ];
    assert!(matches!(
        SmsgListInventory::try_new(
            Guid::new(0),
            VendorInventoryContents::Items(unrepresentable_count)
        ),
        Err(VendorError::CountTooLarge {
            count: 256,
            maximum: 150
        })
    ));
    assert!(matches!(
        SmsgListInventory::try_new(Guid::new(0), VendorInventoryContents::Items(Vec::new())),
        Err(VendorError::EmptyItemRecords)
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
fn repair_guild_bank_octet_preserves_all_raw_values() {
    let bytes = fixture(include_str!(
        "fixtures/spec_035/repair-item-request-raw-flag.hex"
    ));
    let expected = CmsgRepairItem::new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
    );
    let decoded = CmsgRepairItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.npc_guid(), expected.npc_guid());
    assert_eq!(decoded.item_guid(), expected.item_guid());
    assert_eq!(decoded.from_guild_bank(), 0xFE);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgRepairItem::decode_body);

    let mut bytes = fixture(include_str!("fixtures/spec_035/repair-item-request.hex"));
    for raw_flag in 0..=u8::MAX {
        if let Some(last) = bytes.last_mut() {
            *last = raw_flag;
        }
        let expected = CmsgRepairItem::new(
            Guid::new(0x0102_0304_0506_0708),
            Guid::new(0x1122_3344_5566_7788),
            raw_flag,
        );
        let decoded = CmsgRepairItem::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "raw flag {raw_flag:#04x}");
        assert_eq!(decoded.encode_body().unwrap(), bytes);
    }
}

#[test]
fn trainer_request_and_failure_literals_match_reviewed_bodies() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    let bytes = fixture(include_str!("fixtures/spec_035/trainer-list-request.hex"));
    let expected = CmsgTrainerList::new(guid);
    let decoded = CmsgTrainerList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.guid(), guid);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgTrainerList::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_035/trainer-buy-spell-request.hex"
    ));
    let expected = CmsgTrainerBuySpell::new(guid, 0xA1B2_C3D4);
    let decoded = CmsgTrainerBuySpell::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.spell_id(), 0xA1B2_C3D4);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgTrainerBuySpell::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_035/trainer-buy-failed.hex"));
    let expected = SmsgTrainerBuyFailed::new(guid, 0xA1B2_C3D4, 0xFEDC_BA98);
    let decoded = SmsgTrainerBuyFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.reason(), 0xFEDC_BA98);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgTrainerBuyFailed::decode_body);
}

#[test]
fn trainer_list_counted_records_and_raw_greetings_match_literals() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    let bytes = fixture(include_str!("fixtures/spec_035/trainer-list-empty.hex"));
    let expected = SmsgTrainerList::try_new(
        guid,
        0x1122_3344,
        Vec::new(),
        WireCString::try_from_bytes(b"Hi").unwrap(),
    )
    .unwrap();
    let decoded = SmsgTrainerList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.spells().len(), 0);
    assert_eq!(decoded.greeting().as_bytes(), b"Hi");
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_string_body_boundaries(&bytes, SmsgTrainerList::decode_body);

    let first = TrainerSpell::from(TrainerSpellFields {
        spell_id: 0x1122_3344,
        state: 0xA7,
        spell_cost: 0x5566_7788,
        talent_point_cost: 0x99AA_BBCC,
        first_rank: 0xDDEE_FF00,
        required_level: 0x3C,
        required_skill: 0x0102_0304,
        required_skill_value: 0x1122_3344,
        required_spells: [0x5566_7788, 0x99AA_BBCC, 0xDDEE_FF00],
    });
    let second = TrainerSpell::from(TrainerSpellFields {
        spell_id: 0x0102_0304,
        state: 0x02,
        spell_cost: 0,
        talent_point_cost: 0x8000_0001,
        first_rank: u32::MAX,
        required_level: 0x7F,
        required_skill: 0xAABB_CCDD,
        required_skill_value: 0x0001_0203,
        required_spells: [0, 1, u32::MAX],
    });
    let bytes = fixture(include_str!(
        "fixtures/spec_035/trainer-list-two-spells.hex"
    ));
    let expected = SmsgTrainerList::try_new(
        guid,
        0xAABB_CCDD,
        vec![first, second],
        WireCString::try_from_bytes(b"Trainer!").unwrap(),
    )
    .unwrap();
    let decoded = SmsgTrainerList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.spells().len(), 2);
    assert_eq!(decoded.spells()[0].state(), 0xA7);
    assert_eq!(decoded.spells()[1].required_spells(), [0, 1, u32::MAX]);
    assert_eq!(decoded.greeting().as_bytes(), b"Trainer!");
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_string_body_boundaries(&bytes, SmsgTrainerList::decode_body);

    let impossible_count = fixture("08 07 06 05 04 03 02 01 00 00 00 00 ff ff ff ff");
    assert!(
        SmsgTrainerList::decode_body(&impossible_count).is_err_and(|error| is_truncated(&error))
    );
}

#[test]
fn bank_messages_preserve_full_guids_and_raw_result_words() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    let activation = fixture(include_str!("fixtures/spec_035/banker-activate.hex"));
    let expected_activation = CmsgBankerActivate::new(guid);
    let decoded_activation = CmsgBankerActivate::decode_body(&activation).unwrap();
    assert_eq!(decoded_activation, expected_activation);
    assert_eq!(
        expected_activation.encoded_body_len().unwrap(),
        activation.len()
    );
    assert_eq!(expected_activation.encode_body().unwrap(), activation);
    assert_body_boundaries(&activation, CmsgBankerActivate::decode_body);

    let show = fixture(include_str!("fixtures/spec_035/show-bank.hex"));
    let expected_show = SmsgShowBank::new(guid);
    let decoded_show = SmsgShowBank::decode_body(&show).unwrap();
    assert_eq!(decoded_show, expected_show);
    assert_eq!(expected_show.encoded_body_len().unwrap(), show.len());
    assert_eq!(expected_show.encode_body().unwrap(), show);
    assert_body_boundaries(&show, SmsgShowBank::decode_body);

    let buy = fixture(include_str!("fixtures/spec_035/buy-bank-slot.hex"));
    let expected_buy = CmsgBuyBankSlot::new(guid);
    let decoded_buy = CmsgBuyBankSlot::decode_body(&buy).unwrap();
    assert_eq!(decoded_buy, expected_buy);
    assert_eq!(expected_buy.encoded_body_len().unwrap(), buy.len());
    assert_eq!(expected_buy.encode_body().unwrap(), buy);
    assert_body_boundaries(&buy, CmsgBuyBankSlot::decode_body);

    for (bytes, raw) in [
        (
            fixture(include_str!(
                "fixtures/spec_035/buy-bank-slot-result-success.hex"
            )),
            3,
        ),
        (
            fixture(include_str!(
                "fixtures/spec_035/buy-bank-slot-result-unknown.hex"
            )),
            0xDEAD_BEEF,
        ),
    ] {
        let expected = SmsgBuyBankSlotResult::new(raw);
        let decoded = SmsgBuyBankSlotResult::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.result(), raw);
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        assert_body_boundaries(&bytes, SmsgBuyBankSlotResult::decode_body);
    }
}

#[test]
fn bank_item_transfer_messages_keep_distinct_opcodes_and_bytes() {
    let store = fixture(include_str!("fixtures/spec_035/autostore-bank-item.hex"));
    let expected_store = CmsgAutostoreBankItem::new(0xFE, 0x81);
    let decoded_store = CmsgAutostoreBankItem::decode_body(&store).unwrap();
    assert_eq!(decoded_store, expected_store);
    assert_eq!(expected_store.encoded_body_len().unwrap(), store.len());
    assert_eq!(expected_store.encode_body().unwrap(), store);
    assert_body_boundaries(&store, CmsgAutostoreBankItem::decode_body);

    let bank = fixture(include_str!("fixtures/spec_035/autobank-item.hex"));
    let expected_bank = CmsgAutobankItem::new(0x12, 0x34);
    let decoded_bank = CmsgAutobankItem::decode_body(&bank).unwrap();
    assert_eq!(decoded_bank, expected_bank);
    assert_eq!(expected_bank.encoded_body_len().unwrap(), bank.len());
    assert_eq!(expected_bank.encode_body().unwrap(), bank);
    assert_body_boundaries(&bank, CmsgAutobankItem::decode_body);
    assert_ne!(CmsgAutostoreBankItem::OPCODE, CmsgAutobankItem::OPCODE);
}

#[test]
fn auction_sell_counted_records_match_single_and_multiple_literals() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    let one_bytes = fixture(include_str!("fixtures/spec_035/auction-sell-one-item.hex"));
    let one = CmsgAuctionSellItem::try_new(
        guid,
        vec![AuctionItem::new(Guid::new(0x1122_3344_5566_7788), 7)],
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
    )
    .unwrap();
    let decoded_one = CmsgAuctionSellItem::decode_body(&one_bytes).unwrap();
    assert_eq!(decoded_one, one);
    assert_eq!(decoded_one.items().len(), 1);
    assert_eq!(one.encoded_body_len().unwrap(), 36);
    assert_eq!(one.encode_body().unwrap(), one_bytes);
    assert_body_boundaries(&one_bytes, CmsgAuctionSellItem::decode_body);

    let many_bytes = fixture(include_str!("fixtures/spec_035/auction-sell-two-items.hex"));
    let many = CmsgAuctionSellItem::try_new(
        guid,
        vec![
            AuctionItem::new(Guid::new(0x1122_3344_5566_7788), 0xA1B2_C3D4),
            AuctionItem::new(Guid::new(0xFEDC_BA98_7654_3210), 0x0102_0304),
        ],
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
    )
    .unwrap();
    let decoded_many = CmsgAuctionSellItem::decode_body(&many_bytes).unwrap();
    assert_eq!(decoded_many, many);
    assert_eq!(decoded_many.items().len(), 2);
    assert_eq!(many.encoded_body_len().unwrap(), 48);
    assert_eq!(many.encode_body().unwrap(), many_bytes);
    assert_body_boundaries(&many_bytes, CmsgAuctionSellItem::decode_body);

    let impossible_count = fixture("08 07 06 05 04 03 02 01 ff ff ff ff");
    assert!(
        CmsgAuctionSellItem::decode_body(&impossible_count)
            .is_err_and(|error| is_truncated(&error))
    );
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_035/auction-sell-zero-items.hex"
    ));
    let empty = CmsgAuctionSellItem::try_new(guid, Vec::new(), 0, 0, 0).unwrap();
    assert_eq!(empty.encoded_body_len().unwrap(), 24);
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_eq!(
        CmsgAuctionSellItem::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_body_boundaries(&empty_bytes, CmsgAuctionSellItem::decode_body);
}

#[test]
fn trainer_success_literal_matches_reviewed_source_body() {
    let info = opcode_info(0x01B3).unwrap();
    assert_eq!(info.canonical_name(), "SMSG_TRAINER_BUY_SUCCEEDED");
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(info.evidence_status(), EvidenceStatus::LayoutCandidate);

    let bytes = fixture(include_str!("fixtures/spec_035/trainer-buy-succeeded.hex"));
    let expected = SmsgTrainerBuySucceeded::new(Guid::new(0x0102_0304_0506_0708), 0xA1B2_C3D4);
    let decoded = SmsgTrainerBuySucceeded::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgTrainerBuySucceeded::decode_body);
}

proptest! {
    #[test]
    fn structured_counted_messages_roundtrip(
        guid in proptest::arbitrary::any::<u64>(),
        trainer_type in proptest::arbitrary::any::<u32>(),
        raw_spells in collection::vec(
            (
                proptest::arbitrary::any::<u32>(),
                proptest::arbitrary::any::<u8>(),
                proptest::arbitrary::any::<u32>(),
                proptest::arbitrary::any::<u32>(),
                proptest::arbitrary::any::<u32>(),
                proptest::arbitrary::any::<u8>(),
                proptest::arbitrary::any::<u32>(),
                proptest::arbitrary::any::<u32>(),
                [
                    proptest::arbitrary::any::<u32>(),
                    proptest::arbitrary::any::<u32>(),
                    proptest::arbitrary::any::<u32>(),
                ],
            ),
            0..5,
        ),
        raw_items in collection::vec(
            (proptest::arbitrary::any::<u64>(), proptest::arbitrary::any::<u32>()),
            0..5,
        ),
    ) {
        let spells = raw_spells
            .into_iter()
            .map(|(spell_id, state, cost, points, first_rank, level, skill, value, required)| {
                TrainerSpell::from(TrainerSpellFields {
                    spell_id,
                    state,
                    spell_cost: cost,
                    talent_point_cost: points,
                    first_rank,
                    required_level: level,
                    required_skill: skill,
                    required_skill_value: value,
                    required_spells: required,
                })
            })
            .collect();
        let trainer = SmsgTrainerList::try_new(
            Guid::new(guid),
            trainer_type,
            spells,
            WireCString::try_from_bytes(b"greet").unwrap(),
        )
        .unwrap();
        let trainer_bytes = trainer.encode_body().unwrap();
        prop_assert_eq!(trainer.encoded_body_len().unwrap(), trainer_bytes.len());
        prop_assert_eq!(SmsgTrainerList::decode_body(&trainer_bytes).unwrap(), trainer);

        let items = raw_items
            .into_iter()
            .map(|(item_guid, count)| AuctionItem::new(Guid::new(item_guid), count))
            .collect();
        let auction = CmsgAuctionSellItem::try_new(
            Guid::new(guid),
            items,
            trainer_type,
            u32::MAX,
            0,
        )
        .unwrap();
        let auction_bytes = auction.encode_body().unwrap();
        prop_assert_eq!(auction.encoded_body_len().unwrap(), auction_bytes.len());
        prop_assert_eq!(CmsgAuctionSellItem::decode_body(&auction_bytes).unwrap(), auction);
    }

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
        if let Ok(value) = CmsgTrainerList::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgTrainerList::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(value) = CmsgTrainerBuySpell::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgTrainerBuySucceeded::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgTrainerBuyFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgBankerActivate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgShowBank::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgBuyBankSlot::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgBuyBankSlotResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgAuctionSellItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(value) = CmsgAutostoreBankItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgAutobankItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
