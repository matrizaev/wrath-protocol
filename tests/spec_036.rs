//! SPEC-036 provisional SPEC-070 loot message regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError};
use wrath_protocol::world::messages::loot::{
    CmsgAutostoreLootItem, CmsgLoot, CmsgLootRelease, LootError, LootItem, LootResponseBody,
    SmsgLootReleaseResponse, SmsgLootRemoved, SmsgLootResponse,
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
            | LootError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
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
    let expected = SmsgLootResponse::new(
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
    let expected = SmsgLootResponse::new(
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
    let expected = SmsgLootResponse::new(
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
        SmsgLootResponse::new(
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
        SmsgLootResponse::new(Guid::new(0), 1, LootResponseBody::Error { error: 0 }),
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
    let max_count = SmsgLootResponse::new(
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
        SmsgLootResponse::new(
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
