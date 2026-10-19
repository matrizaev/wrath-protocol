//! SPEC-036 loot, money, notification, and roll codec regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError, WireCString};
use wrath_protocol::world::messages::loot::{
    CmsgAutostoreLootItem, CmsgLoot, CmsgLootMasterGive, CmsgLootMoney, CmsgLootRelease,
    CmsgLootRoll, CmsgOptOutOfLoot, CmsgStoreLootInSlot, LootError, LootItem, LootResponseBody,
    MsgRandomRollClient, MsgRandomRollServer, SmsgLootAllPassed, SmsgLootClearMoney,
    SmsgLootItemNotify, SmsgLootList, SmsgLootMasterList, SmsgLootMoneyNotify,
    SmsgLootReleaseResponse, SmsgLootRemoved, SmsgLootResponse, SmsgLootRoll, SmsgLootRollWon,
    SmsgLootSlotChanged, SmsgLootStartRoll,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, EvidenceStatus, ServerOpcode, opcode_info,
    resolve_client_opcode, resolve_server_opcode,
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

fn is_truncated(error: &LootError) -> bool {
    matches!(
        error,
        LootError::Read(ReadError::Truncated { .. })
            | LootError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            ))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_body_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, LootError>) {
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
        Err(LootError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn opcodes_match_native_directions() {
    assert_eq!(CmsgAutostoreLootItem::OPCODE, 0x0108);
    assert_eq!(CmsgLoot::OPCODE, 0x015D);
    assert_eq!(CmsgLootRelease::OPCODE, 0x015F);
    assert_eq!(SmsgLootResponse::OPCODE, 0x0160);
    assert_eq!(SmsgLootReleaseResponse::OPCODE, 0x0161);
    assert_eq!(SmsgLootRemoved::OPCODE, 0x0162);
}

#[test]
fn client_opcode_constants_use_u32_header_width() {
    let opcodes: [u32; 9] = [
        CmsgAutostoreLootItem::OPCODE,
        CmsgStoreLootInSlot::OPCODE,
        CmsgLoot::OPCODE,
        CmsgLootMoney::OPCODE,
        CmsgLootRelease::OPCODE,
        MsgRandomRollClient::OPCODE,
        CmsgLootRoll::OPCODE,
        CmsgLootMasterGive::OPCODE,
        CmsgOptOutOfLoot::OPCODE,
    ];
    assert_eq!(
        opcodes,
        [
            0x0108, 0x0109, 0x015D, 0x015E, 0x015F, 0x01FB, 0x02A0, 0x02A3, 0x0409
        ]
    );
}

#[test]
fn fixed_loot_literals_match_fields_lengths_and_boundaries() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/autostore-loot-item-raw-slot.hex"
    ));
    let expected = CmsgAutostoreLootItem { item_slot: 0xFE };
    let decoded = CmsgAutostoreLootItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutostoreLootItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/loot-request-full-guid.hex"));
    let expected = CmsgLoot {
        guid: Guid::new(0x0102_0304_0506_0708),
    };
    let decoded = CmsgLoot::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgLoot::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-release-request-full-guid.hex"
    ));
    let expected = CmsgLootRelease {
        guid: Guid::new(0x8877_6655_4433_2211),
    };
    let decoded = CmsgLootRelease::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgLootRelease::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-release-response-raw-result.hex"
    ));
    let expected = SmsgLootReleaseResponse {
        guid: Guid::new(0x0102_0304_0506_0708),
        result: 0xFE,
    };
    let decoded = SmsgLootReleaseResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootReleaseResponse::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/loot-removed-raw-slot.hex"));
    let expected = SmsgLootRemoved { slot: 0x80 };
    let decoded = SmsgLootRemoved::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootRemoved::decode_body);
}

#[test]
fn loot_response_literals_cover_error_empty_success_and_raw_items() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-error-didnt-kill-10b.hex"
    ));
    let expected = SmsgLootResponse::try_new(
        Guid::new(0x0102_0304_0506_0708),
        0,
        LootResponseBody::Error { error: 0 },
    )
    .unwrap();
    let decoded = SmsgLootResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), 10);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootResponse::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/loot-empty-success.hex"));
    let expected = SmsgLootResponse::try_new(
        Guid::new(0x0102_0304_0506_0708),
        1,
        LootResponseBody::Items {
            gold: 0x1234_5678,
            items: Vec::new(),
        },
    )
    .unwrap();
    let decoded = SmsgLootResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), 14);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootResponse::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-two-items-raw-fields.hex"
    ));
    let expected = SmsgLootResponse::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        LootResponseBody::Items {
            gold: 0xA1B2_C3D4,
            items: vec![
                LootItem {
                    slot: 0x11,
                    item_id: 0x0102_0304,
                    count: 0x1122_3344,
                    display_id: 0x5566_7788,
                    random_suffix: 0x99AA_BBCC,
                    random_property: 0xDDEE_FF00,
                    slot_type: 0xFE,
                },
                LootItem {
                    slot: 0x80,
                    item_id: u32::MAX,
                    count: 0,
                    display_id: 0x0102_0304,
                    random_suffix: 0x8000_0000,
                    random_property: 0x7FFF_FFFF,
                    slot_type: 0xFD,
                },
            ],
        },
    )
    .unwrap();
    let decoded = SmsgLootResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootResponse::decode_body);
    assert_eq!(decoded.loot_method(), 0xFE);
}

#[test]
fn loot_response_selector_and_count_boundaries_are_validated() {
    assert!(matches!(
        SmsgLootResponse::try_new(
            Guid::new(0),
            0,
            LootResponseBody::Items {
                gold: 0,
                items: Vec::new(),
            },
        ),
        Err(LootError::ResponseShape {
            loot_method: 0,
            has_error_body: false,
        })
    ));
    assert!(matches!(
        SmsgLootResponse::try_new(Guid::new(0), 1, LootResponseBody::Error { error: 0 }),
        Err(LootError::ResponseShape {
            loot_method: 1,
            has_error_body: true,
        })
    ));

    let item = LootItem {
        slot: u8::MAX,
        item_id: u32::MAX,
        count: u32::MAX,
        display_id: u32::MAX,
        random_suffix: u32::MAX,
        random_property: u32::MAX,
        slot_type: u8::MAX,
    };
    let max_count = SmsgLootResponse::try_new(
        Guid::new(0),
        1,
        LootResponseBody::Items {
            gold: u32::MAX,
            items: vec![item; 255],
        },
    )
    .unwrap();
    let bytes = max_count.encode_body().unwrap();
    assert_eq!(bytes.len(), 14 + 255 * 22);
    assert_eq!(SmsgLootResponse::decode_body(&bytes).unwrap(), max_count);

    assert!(matches!(
        SmsgLootResponse::try_new(
            Guid::new(0),
            1,
            LootResponseBody::Items {
                gold: 0,
                items: vec![item; 256],
            },
        ),
        Err(LootError::CountTooLarge {
            count: 256,
            maximum: u8::MAX,
        })
    ));

    let two_items = fixture(include_str!(
        "fixtures/spec_036/loot-two-items-raw-fields.hex"
    ));
    let one_record_prefix = two_items.get(..36).unwrap();
    assert!(
        SmsgLootResponse::decode_body(one_record_prefix).is_err_and(|error| is_truncated(&error))
    );
}

proptest! {
    #[test]
    fn arbitrary_loot_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..128)) {
        if let Ok(value) = CmsgAutostoreLootItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgLoot::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = CmsgLootRelease::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgLootResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(value) = SmsgLootReleaseResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(value) = SmsgLootRemoved::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}

#[test]
fn opcode_catalog_marks_all_admitted_loot_directions_and_dynamic_catalog_only() {
    assert_eq!(CmsgStoreLootInSlot::OPCODE, 0x0109);
    assert_eq!(CmsgLootMoney::OPCODE, 0x015E);
    assert_eq!(SmsgLootMoneyNotify::OPCODE, 0x0163);
    assert_eq!(SmsgLootItemNotify::OPCODE, 0x0164);
    assert_eq!(SmsgLootClearMoney::OPCODE, 0x0165);
    assert_eq!(MsgRandomRollClient::OPCODE, 0x01FB);
    assert_eq!(MsgRandomRollServer::OPCODE, 0x01FB);
    assert_eq!(SmsgLootAllPassed::OPCODE, 0x029E);
    assert_eq!(SmsgLootRollWon::OPCODE, 0x029F);
    assert_eq!(CmsgLootRoll::OPCODE, 0x02A0);
    assert_eq!(SmsgLootStartRoll::OPCODE, 0x02A1);
    assert_eq!(SmsgLootRoll::OPCODE, 0x02A2);
    assert_eq!(CmsgLootMasterGive::OPCODE, 0x02A3);
    assert_eq!(SmsgLootMasterList::OPCODE, 0x02A4);
    assert_eq!(SmsgLootList::OPCODE, 0x03F9);
    assert_eq!(CmsgOptOutOfLoot::OPCODE, 0x0409);
    assert_eq!(SmsgLootSlotChanged::OPCODE, 0x04FD);

    let client_to_server: [u16; 9] = [
        0x0108, 0x0109, 0x015D, 0x015E, 0x015F, 0x01FB, 0x02A0, 0x02A3, 0x0409,
    ];
    for opcode in client_to_server {
        let info = resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued,
            "{opcode:#06X}"
        );
    }

    let server_to_client = [
        0x0160, 0x0161, 0x0162, 0x0163, 0x0164, 0x0165, 0x01FB, 0x029E, 0x029F, 0x02A1, 0x02A2,
        0x02A4, 0x03F9, 0x04FD,
    ];
    for opcode in server_to_client {
        let info = resolve_server_opcode(ServerOpcode::new(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued,
            "{opcode:#06X}"
        );
    }

    let dynamic = opcode_info(0x0469).unwrap();
    assert_eq!(dynamic.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        dynamic.evidence_status(),
        EvidenceStatus::ReviewedCatalogOnly
    );
}

#[test]
fn native_three_octet_store_request_and_empty_money_bodies_are_exact() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/store-loot-in-slot-three-octets.hex"
    ));
    let expected = CmsgStoreLootInSlot {
        fields: [0xF1, 0x82, 0x43],
    };
    assert_eq!(CmsgStoreLootInSlot::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 3);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgStoreLootInSlot::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/loot-money-empty.hex"));
    let request = CmsgLootMoney;
    assert_eq!(CmsgLootMoney::decode_body(&bytes).unwrap(), request);
    assert_eq!(request.encoded_body_len(), 0);
    assert_eq!(request.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgLootMoney::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/clear-money-empty.hex"));
    let notification = SmsgLootClearMoney;
    assert_eq!(
        SmsgLootClearMoney::decode_body(&bytes).unwrap(),
        notification
    );
    assert_eq!(notification.encoded_body_len(), 0);
    assert_eq!(notification.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootClearMoney::decode_body);
}

#[test]
fn money_notification_retains_noncanonical_flag_byte() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-money-notify-raw-byte.hex"
    ));
    let expected = SmsgLootMoneyNotify {
        amount: 0xA1B2_C3D4,
        alone: 0xFE,
    };
    assert_eq!(SmsgLootMoneyNotify::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 5);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootMoneyNotify::decode_body);
}

#[test]
fn random_roll_directions_have_distinct_exact_layouts() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/random-roll-client-raw-bounds.hex"
    ));
    let request = MsgRandomRollClient {
        minimum: 0x0102_0304,
        maximum: 0xA1B2_C3D4,
    };
    assert_eq!(MsgRandomRollClient::decode_body(&bytes).unwrap(), request);
    assert_eq!(request.encoded_body_len(), 8);
    assert_eq!(request.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, MsgRandomRollClient::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/random-roll-server-full-guid.hex"
    ));
    let response = MsgRandomRollServer {
        minimum: 0x0102_0304,
        maximum: 0xA1B2_C3D4,
        actual_roll: 0x5566_7788,
        roller: Guid::new(0x1122_3344_5566_7788),
    };
    assert_eq!(MsgRandomRollServer::decode_body(&bytes).unwrap(), response);
    assert_eq!(response.encoded_body_len(), 20);
    assert_eq!(response.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, MsgRandomRollServer::decode_body);
}

#[test]
fn loot_roll_literals_preserve_all_raw_words_and_bytes() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-all-passed-raw-fields.hex"
    ));
    let all_passed = SmsgLootAllPassed {
        looted_target: Guid::new(0x0102_0304_0506_0708),
        loot_slot: 0x1112_1314,
        item_id: 0x2122_2324,
        item_random_property: 0x3132_3334,
        item_random_suffix: 0x4142_4344,
    };
    assert_eq!(SmsgLootAllPassed::decode_body(&bytes).unwrap(), all_passed);
    assert_eq!(all_passed.encoded_body_len(), 24);
    assert_eq!(all_passed.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootAllPassed::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-roll-won-raw-values.hex"
    ));
    let won = SmsgLootRollWon {
        looted_target: Guid::new(0x1122_3344_5566_7788),
        loot_slot: 0x0102_0304,
        item_id: 0xA1A2_A3A4,
        item_random_suffix: 0xB1B2_B3B4,
        item_random_property: 0xC1C2_C3C4,
        winning_player: Guid::new(0x8877_6655_4433_2211),
        winning_roll: 0xE7,
        vote: 0xFE,
    };
    assert_eq!(SmsgLootRollWon::decode_body(&bytes).unwrap(), won);
    assert_eq!(won.encoded_body_len(), 34);
    assert_eq!(won.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootRollWon::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-roll-request-raw-vote.hex"
    ));
    let request = CmsgLootRoll {
        item: Guid::new(0x1020_3040_5060_7080),
        item_slot: 0xFEDC_BA98,
        vote: 0xFE,
    };
    assert_eq!(CmsgLootRoll::decode_body(&bytes).unwrap(), request);
    assert_eq!(request.encoded_body_len(), 13);
    assert_eq!(request.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgLootRoll::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_036/loot-roll-raw-bytes.hex"));
    let roll = SmsgLootRoll {
        creature: Guid::new(0x0102_0304_0506_0708),
        loot_slot: 0x1122_3344,
        player: Guid::new(0x8877_6655_4433_2211),
        item_id: 0x2233_4455,
        item_random_suffix: 0x3344_5566,
        item_random_property: 0x4455_6677,
        roll_number: 0x88,
        vote: 0xFE,
        auto_pass: 0xBC,
    };
    assert_eq!(SmsgLootRoll::decode_body(&bytes).unwrap(), roll);
    assert_eq!(roll.encoded_body_len(), 35);
    assert_eq!(roll.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootRoll::decode_body);
}

#[test]
fn start_roll_has_native_item_count_word_and_37_byte_boundary() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-start-roll-native-37-byte.hex"
    ));
    let expected = SmsgLootStartRoll {
        creature: Guid::new(0x0102_0304_0506_0708),
        map_id: 0x1122_3344,
        loot_slot: 0x2233_4455,
        item_id: 0x3344_5566,
        item_random_suffix: 0x4455_6677,
        item_random_property: 0x5566_7788,
        item_count: 0x6677_8899,
        countdown_ms: 0x7788_99AA,
        flags: 0xF3,
    };
    assert_eq!(bytes.len(), 37);
    assert_eq!(SmsgLootStartRoll::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 37);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootStartRoll::decode_body);
    let wow_messages_candidate_len = bytes.get(..33).unwrap();
    assert!(
        SmsgLootStartRoll::decode_body(wow_messages_candidate_len)
            .is_err_and(|error| is_truncated(&error))
    );
}

#[test]
fn master_loot_messages_validate_count_and_packed_guid_boundaries() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-master-give-two-full-guids.hex"
    ));
    let give = CmsgLootMasterGive {
        loot: Guid::new(0x0102_0304_0506_0708),
        slot_id: 0xA5,
        player: Guid::new(0x8877_6655_4433_2211),
    };
    assert_eq!(CmsgLootMasterGive::decode_body(&bytes).unwrap(), give);
    assert_eq!(give.encoded_body_len(), 17);
    assert_eq!(give.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgLootMasterGive::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-master-list-two-guid.hex"
    ));
    let list = SmsgLootMasterList::try_new(vec![
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x8877_6655_4433_2211),
    ])
    .unwrap();
    assert_eq!(SmsgLootMasterList::decode_body(&bytes).unwrap(), list);
    assert_eq!(list.encoded_body_len().unwrap(), 17);
    assert_eq!(list.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootMasterList::decode_body);
    assert_eq!(
        SmsgLootMasterList::decode_body(&[0]).unwrap().players(),
        &[]
    );
    assert!(matches!(
        SmsgLootMasterList::decode_body(&[1, 1, 2, 3]),
        Err(LootError::Read(ReadError::Truncated { .. }))
    ));

    let maximum = SmsgLootMasterList::try_new(vec![Guid::new(u64::MAX); 255]).unwrap();
    let maximum_bytes = maximum.encode_body().unwrap();
    assert_eq!(maximum_bytes.len(), 2041);
    assert_eq!(
        SmsgLootMasterList::decode_body(&maximum_bytes).unwrap(),
        maximum
    );
    assert!(matches!(
        SmsgLootMasterList::try_new(vec![Guid::new(0); 256]),
        Err(LootError::CountTooLarge {
            count: 256,
            maximum: u8::MAX,
        })
    ));

    let bytes = fixture(include_str!("fixtures/spec_036/loot-list-packed-guids.hex"));
    let notification = SmsgLootList {
        creature: Guid::new(0x0102_0304_0506_0708),
        master_looter: Guid::new(0x0708),
        group_looter: Guid::new(0xFE),
    };
    assert_eq!(SmsgLootList::decode_body(&bytes).unwrap(), notification);
    assert_eq!(notification.encoded_body_len().unwrap(), 13);
    assert_eq!(notification.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootList::decode_body);

    let noncanonical = [8, 7, 6, 5, 4, 3, 2, 1, 1, 0, 0];
    let decoded = SmsgLootList::decode_body(&noncanonical).unwrap();
    assert_eq!(decoded.master_looter, Guid::new(0));
    assert_eq!(decoded.group_looter, Guid::new(0));
    assert_eq!(
        decoded.encode_body().unwrap(),
        [8, 7, 6, 5, 4, 3, 2, 1, 0, 0]
    );
}

#[test]
fn opt_out_preserves_full_u32_and_item_notification_preserves_raw_cstring() {
    let bytes = fixture(include_str!("fixtures/spec_036/opt-out-raw-u32.hex"));
    let request = CmsgOptOutOfLoot {
        pass_on_loot: 0xFEED_CAFE,
    };
    assert_eq!(CmsgOptOutOfLoot::decode_body(&bytes).unwrap(), request);
    assert_eq!(request.encoded_body_len(), 4);
    assert_eq!(request.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgOptOutOfLoot::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-item-notify-raw-cstring.hex"
    ));
    let notification = SmsgLootItemNotify {
        source: Guid::new(0x0102_0304_0506_0708),
        unknown_0: 0xFE,
        unknown_1: 0x81,
        unknown_word: 0xA1B2_C3D4,
        text: WireCString::try_from_bytes(&[b'h', b'i', 0xFF]).unwrap(),
    };
    assert_eq!(
        SmsgLootItemNotify::decode_body(&bytes).unwrap(),
        notification
    );
    assert_eq!(notification.encoded_body_len().unwrap(), 18);
    assert_eq!(notification.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootItemNotify::decode_body);
    assert!(matches!(
        SmsgLootItemNotify::decode_body(&bytes[..14]),
        Err(LootError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { .. }
        )))
    ));
}

#[test]
fn loot_slot_changed_retains_five_native_words() {
    let bytes = fixture(include_str!(
        "fixtures/spec_036/loot-slot-changed-five-raw-words.hex"
    ));
    let changed = SmsgLootSlotChanged {
        source: Guid::new(0x1122_3344_5566_7788),
        slot: 0xFE,
        values: [
            0x0102_0304,
            0x1122_3344,
            0x5566_7788,
            0x99AA_BBCC,
            0xDDEE_FF00,
        ],
    };
    assert_eq!(SmsgLootSlotChanged::decode_body(&bytes).unwrap(), changed);
    assert_eq!(changed.encoded_body_len(), 29);
    assert_eq!(changed.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgLootSlotChanged::decode_body);
}

#[expect(
    clippy::unwrap_used,
    reason = "successfully decoded values must remain encodable and decode again"
)]
fn check_round_trip<T: std::fmt::Debug + PartialEq>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, LootError>,
    encode: fn(&T) -> Result<Vec<u8>, LootError>,
) {
    if let Ok(value) = decode(input) {
        let encoded = encode(&value).unwrap();
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, value);
    }
}

proptest! {
    #[test]
    fn arbitrary_loot_payloads_do_not_panic_and_successful_values_round_trip(
        bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..256)
    ) {
        check_round_trip(&bytes, CmsgStoreLootInSlot::decode_body, CmsgStoreLootInSlot::encode_body);
        check_round_trip(&bytes, CmsgLootMoney::decode_body, CmsgLootMoney::encode_body);
        check_round_trip(&bytes, SmsgLootMoneyNotify::decode_body, SmsgLootMoneyNotify::encode_body);
        check_round_trip(&bytes, SmsgLootClearMoney::decode_body, SmsgLootClearMoney::encode_body);
        check_round_trip(&bytes, MsgRandomRollClient::decode_body, MsgRandomRollClient::encode_body);
        check_round_trip(&bytes, MsgRandomRollServer::decode_body, MsgRandomRollServer::encode_body);
        check_round_trip(&bytes, SmsgLootAllPassed::decode_body, SmsgLootAllPassed::encode_body);
        check_round_trip(&bytes, SmsgLootRollWon::decode_body, SmsgLootRollWon::encode_body);
        check_round_trip(&bytes, CmsgLootRoll::decode_body, CmsgLootRoll::encode_body);
        check_round_trip(&bytes, SmsgLootStartRoll::decode_body, SmsgLootStartRoll::encode_body);
        check_round_trip(&bytes, SmsgLootRoll::decode_body, SmsgLootRoll::encode_body);
        check_round_trip(&bytes, CmsgLootMasterGive::decode_body, CmsgLootMasterGive::encode_body);
        check_round_trip(&bytes, SmsgLootMasterList::decode_body, SmsgLootMasterList::encode_body);
        check_round_trip(&bytes, SmsgLootList::decode_body, SmsgLootList::encode_body);
        check_round_trip(&bytes, CmsgOptOutOfLoot::decode_body, CmsgOptOutOfLoot::encode_body);
        check_round_trip(&bytes, SmsgLootItemNotify::decode_body, SmsgLootItemNotify::encode_body);
        check_round_trip(&bytes, SmsgLootSlotChanged::decode_body, SmsgLootSlotChanged::encode_body);
    }
}
