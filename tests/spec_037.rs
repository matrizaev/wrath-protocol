//! SPEC-037 trade body byte-compatibility regressions.

use proptest::prelude::{Strategy, any};
use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::Guid;
use wrath_protocol::world::messages::trade::{
    CmsgAcceptTrade, CmsgBeginTrade, CmsgBusyTrade, CmsgCancelTrade, CmsgClearTradeItem,
    CmsgIgnoreTrade, CmsgInitiateTrade, CmsgSetTradeGold, CmsgSetTradeItem, CmsgUnacceptTrade,
    SmsgTradeStatus, SmsgTradeStatusExtended, TradeError, TradeItem, TradeStatus, TradeUpdate,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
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

fn is_truncated(error: &TradeError) -> bool {
    matches!(error, TradeError::Read(ReadError::Truncated { .. }))
}

#[expect(
    clippy::unwrap_used,
    reason = "fixed-layout test slices are bounded by the explicit fixture length"
)]
fn assert_fixed_body<T: std::fmt::Debug + PartialEq>(
    input: &[u8],
    expected: &T,
    expected_len: usize,
    encoded_len: fn(&T) -> Result<usize, TradeError>,
    decode: fn(&[u8]) -> Result<T, TradeError>,
    encode: fn(&T) -> Result<Vec<u8>, TradeError>,
) {
    let decoded = decode(input).unwrap();
    assert_eq!(&decoded, expected);
    assert_eq!(input.len(), expected_len);
    assert_eq!(encoded_len(expected).unwrap(), expected_len);
    assert_eq!(encode(expected).unwrap(), input);

    for end in 0..input.len() {
        let prefix = input.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }

    let mut trailing = input.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(TradeError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn all_trade_opcode_rows_are_implemented_in_the_reviewed_directions() {
    let client_opcodes: [u32; 10] = [
        CmsgInitiateTrade::OPCODE,
        CmsgBeginTrade::OPCODE,
        CmsgBusyTrade::OPCODE,
        CmsgIgnoreTrade::OPCODE,
        CmsgAcceptTrade::OPCODE,
        CmsgUnacceptTrade::OPCODE,
        CmsgCancelTrade::OPCODE,
        CmsgSetTradeItem::OPCODE,
        CmsgClearTradeItem::OPCODE,
        CmsgSetTradeGold::OPCODE,
    ];
    for opcode in client_opcodes {
        let info = resolve_client_opcode(ClientOpcode::new(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
    }
    let server_opcodes: [u16; 2] = [SmsgTradeStatus::OPCODE, SmsgTradeStatusExtended::OPCODE];
    for opcode in server_opcodes {
        let info = resolve_server_opcode(ServerOpcode::new(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
    }

    assert_eq!(CmsgInitiateTrade::OPCODE, 0x0116);
    assert_eq!(CmsgBeginTrade::OPCODE, 0x0117);
    assert_eq!(CmsgBusyTrade::OPCODE, 0x0118);
    assert_eq!(CmsgIgnoreTrade::OPCODE, 0x0119);
    assert_eq!(CmsgAcceptTrade::OPCODE, 0x011A);
    assert_eq!(CmsgUnacceptTrade::OPCODE, 0x011B);
    assert_eq!(CmsgCancelTrade::OPCODE, 0x011C);
    assert_eq!(CmsgSetTradeItem::OPCODE, 0x011D);
    assert_eq!(CmsgClearTradeItem::OPCODE, 0x011E);
    assert_eq!(CmsgSetTradeGold::OPCODE, 0x011F);
    assert_eq!(SmsgTradeStatus::OPCODE, 0x0120);
    assert_eq!(SmsgTradeStatusExtended::OPCODE, 0x0121);
}

#[test]
fn client_request_literals_match_native_field_order_and_exact_sizes() {
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-initiate-trade-full-guid.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgInitiateTrade {
            target: Guid::new(0xEFCD_AB89_6745_2301),
        },
        8,
        CmsgInitiateTrade::encoded_body_len,
        CmsgInitiateTrade::decode_body,
        CmsgInitiateTrade::encode_body,
    );

    let bytes = fixture(include_str!("fixtures/spec_037/cmsg-begin-trade-empty.hex"));
    assert_fixed_body(
        &bytes,
        &CmsgBeginTrade,
        0,
        CmsgBeginTrade::encoded_body_len,
        CmsgBeginTrade::decode_body,
        CmsgBeginTrade::encode_body,
    );
    let bytes = fixture(include_str!("fixtures/spec_037/cmsg-busy-trade-empty.hex"));
    assert_fixed_body(
        &bytes,
        &CmsgBusyTrade,
        0,
        CmsgBusyTrade::encoded_body_len,
        CmsgBusyTrade::decode_body,
        CmsgBusyTrade::encode_body,
    );
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-ignore-trade-empty.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgIgnoreTrade,
        0,
        CmsgIgnoreTrade::encoded_body_len,
        CmsgIgnoreTrade::decode_body,
        CmsgIgnoreTrade::encode_body,
    );

    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-accept-trade-state-index.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgAcceptTrade {
            state_index: 0x89AB_CDEF,
        },
        4,
        CmsgAcceptTrade::encoded_body_len,
        CmsgAcceptTrade::decode_body,
        CmsgAcceptTrade::encode_body,
    );

    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-unaccept-trade-empty.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgUnacceptTrade,
        0,
        CmsgUnacceptTrade::encoded_body_len,
        CmsgUnacceptTrade::decode_body,
        CmsgUnacceptTrade::encode_body,
    );
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-cancel-trade-empty.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgCancelTrade,
        0,
        CmsgCancelTrade::encoded_body_len,
        CmsgCancelTrade::decode_body,
        CmsgCancelTrade::encode_body,
    );
}

#[test]
fn client_item_and_gold_literals_match_native_fields_and_exact_sizes() {
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-set-trade-item-raw-fields.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgSetTradeItem {
            trade_slot: 0x06,
            bag: 0x80,
            slot: 0xFF,
        },
        3,
        CmsgSetTradeItem::encoded_body_len,
        CmsgSetTradeItem::decode_body,
        CmsgSetTradeItem::encode_body,
    );
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-clear-trade-item-raw-slot.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgClearTradeItem { trade_slot: 0xFE },
        1,
        CmsgClearTradeItem::encoded_body_len,
        CmsgClearTradeItem::decode_body,
        CmsgClearTradeItem::encode_body,
    );
    let bytes = fixture(include_str!(
        "fixtures/spec_037/cmsg-set-trade-gold-raw-u32.hex"
    ));
    assert_fixed_body(
        &bytes,
        &CmsgSetTradeGold { gold: 0xA1B2_C3D4 },
        4,
        CmsgSetTradeGold::encoded_body_len,
        CmsgSetTradeGold::decode_body,
        CmsgSetTradeGold::encode_body,
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "known valid status fixtures and bounded strict prefixes must decode"
)]
fn assert_status_fixture(literal: &str, status: TradeStatus) {
    let bytes = fixture(literal);
    let expected = SmsgTradeStatus { status };
    let decoded = SmsgTradeStatus::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            SmsgTradeStatus::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
            "status prefix {end}"
        );
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgTradeStatus::decode_body(&trailing),
        Err(TradeError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn status_selectors_zero_through_eleven_have_independent_boundary_coverage() {
    for (literal, status) in [
        (
            include_str!("fixtures/spec_037/status-00.hex"),
            TradeStatus::Busy,
        ),
        (
            include_str!("fixtures/spec_037/status-01.hex"),
            TradeStatus::BeginTrade {
                partner: Guid::new(0x0807_0605_0403_0201),
            },
        ),
        (
            include_str!("fixtures/spec_037/status-02.hex"),
            TradeStatus::OpenWindow {
                trade_id: 0x1122_3344,
            },
        ),
        (
            include_str!("fixtures/spec_037/status-03.hex"),
            TradeStatus::TradeCanceled,
        ),
        (
            include_str!("fixtures/spec_037/status-04.hex"),
            TradeStatus::TradeAccept,
        ),
        (
            include_str!("fixtures/spec_037/status-05.hex"),
            TradeStatus::Busy2,
        ),
        (
            include_str!("fixtures/spec_037/status-06.hex"),
            TradeStatus::NoTarget,
        ),
        (
            include_str!("fixtures/spec_037/status-07.hex"),
            TradeStatus::BackToTrade,
        ),
        (
            include_str!("fixtures/spec_037/status-08.hex"),
            TradeStatus::TradeComplete,
        ),
        (
            include_str!("fixtures/spec_037/status-09.hex"),
            TradeStatus::TradeRejected,
        ),
        (
            include_str!("fixtures/spec_037/status-0a.hex"),
            TradeStatus::TargetTooFar,
        ),
        (
            include_str!("fixtures/spec_037/status-0b.hex"),
            TradeStatus::WrongFaction,
        ),
    ] {
        assert_status_fixture(literal, status);
    }
}

#[test]
fn status_selectors_twelve_through_twenty_three_have_independent_boundary_coverage() {
    for (literal, status) in [
        (
            include_str!("fixtures/spec_037/status-0c.hex"),
            TradeStatus::CloseWindow {
                inventory_result: 84,
                target_error: 1,
                limited_item_id: 0x5566_7788,
            },
        ),
        (
            include_str!("fixtures/spec_037/status-0d.hex"),
            TradeStatus::Unknown13,
        ),
        (
            include_str!("fixtures/spec_037/status-0e.hex"),
            TradeStatus::IgnoreYou,
        ),
        (
            include_str!("fixtures/spec_037/status-0f.hex"),
            TradeStatus::YouStunned,
        ),
        (
            include_str!("fixtures/spec_037/status-10.hex"),
            TradeStatus::TargetStunned,
        ),
        (
            include_str!("fixtures/spec_037/status-11.hex"),
            TradeStatus::YouDead,
        ),
        (
            include_str!("fixtures/spec_037/status-12.hex"),
            TradeStatus::TargetDead,
        ),
        (
            include_str!("fixtures/spec_037/status-13.hex"),
            TradeStatus::YouLogout,
        ),
        (
            include_str!("fixtures/spec_037/status-14.hex"),
            TradeStatus::TargetLogout,
        ),
        (
            include_str!("fixtures/spec_037/status-15.hex"),
            TradeStatus::TrialAccount,
        ),
        (
            include_str!("fixtures/spec_037/status-16.hex"),
            TradeStatus::Status22 { slot: 0xFF },
        ),
        (
            include_str!("fixtures/spec_037/status-17.hex"),
            TradeStatus::Status23 { slot: 6 },
        ),
    ] {
        assert_status_fixture(literal, status);
    }
}

#[test]
fn trade_status_preserves_non_layout_words_and_rejects_unknown_full_width_selectors() {
    for (literal, expected) in [
        (
            include_str!("fixtures/spec_037/close-high-result.hex"),
            TradeStatus::CloseWindow {
                inventory_result: 0x0000_0104,
                target_error: 1,
                limited_item_id: 0x5566_7788,
            },
        ),
        (
            include_str!("fixtures/spec_037/close-raw.hex"),
            TradeStatus::CloseWindow {
                inventory_result: 0x0000_0104,
                target_error: 0xFE,
                limited_item_id: 0x5566_7788,
            },
        ),
    ] {
        let bytes = fixture(literal);
        let value = SmsgTradeStatus { status: expected };
        assert_eq!(SmsgTradeStatus::decode_body(&bytes).unwrap(), value);
        assert_eq!(value.encode_body().unwrap(), bytes);
    }

    let missing_trade_id = fixture(include_str!("fixtures/spec_037/open-short.hex"));
    assert!(matches!(
        SmsgTradeStatus::decode_body(&missing_trade_id),
        Err(TradeError::Read(ReadError::Truncated { offset: 4, .. }))
    ));
    let trailing_open = fixture(include_str!("fixtures/spec_037/open-trailing.hex"));
    assert!(matches!(
        SmsgTradeStatus::decode_body(&trailing_open),
        Err(TradeError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));

    for (literal, selector) in [
        (include_str!("fixtures/spec_037/unknown-18.hex"), 0x18),
        (include_str!("fixtures/spec_037/unknown-high.hex"), 0x102),
    ] {
        let bytes = fixture(literal);
        assert!(matches!(
            SmsgTradeStatus::decode_body(&bytes),
            Err(TradeError::UnsupportedStatus { actual }) if actual == selector
        ));
    }
}

fn first_trade_item() -> TradeItem {
    TradeItem {
        slot: 2,
        item_id: 0x0102_0304,
        display_id: 0x1112_1314,
        stack_count: 0x2122_2324,
        wrapped: 0xFEED_C0DE,
        gift_creator: Guid::new(0x8899_AABB_CCDD_EEFF),
        enchantment: 0x3132_3334,
        socket_enchantments: [0x4142_4344, 0x5152_5354, 0x6162_6364],
        item_creator: Guid::new(0x1020_3040_5060_7080),
        spell_charges: 0x7172_7374,
        suffix_factor: 0x8182_8384,
        random_property_id: 0x9192_9394,
        lock_id: 0xA1A2_A3A4,
        max_durability: 0xB1B2_B3B4,
        durability: 0xC1C2_C3C4,
    }
}

fn second_trade_item() -> TradeItem {
    TradeItem {
        slot: 0xFE,
        item_id: 0xFEED_BEEF,
        display_id: 0xDEAD_BEEF,
        stack_count: 2,
        wrapped: 0,
        gift_creator: Guid::new(0x0102_0304_0506_0708),
        enchantment: u32::MAX,
        socket_enchantments: [0x1111_1111, 0x2222_2222, 0x3333_3333],
        item_creator: Guid::new(0x8877_6655_4433_2211),
        spell_charges: 0x0102_0304,
        suffix_factor: 0x8000_0000,
        random_property_id: 0x7FFF_FFFF,
        lock_id: 0,
        max_durability: 1234,
        durability: 1000,
    }
}

fn structured_trade_item_strategy() -> impl Strategy<Value = TradeItem> {
    (
        (
            any::<u8>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
        ),
        (any::<u64>(), any::<u32>(), any::<[u32; 3]>()),
        (
            any::<u64>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
            any::<u32>(),
        ),
    )
        .prop_map(
            |(
                (slot, item_id, display_id, stack_count, wrapped),
                (gift_creator, enchantment, socket_enchantments),
                (
                    item_creator,
                    spell_charges,
                    suffix_factor,
                    random_property_id,
                    lock_id,
                    max_durability,
                    durability,
                ),
            )| TradeItem {
                slot,
                item_id,
                display_id,
                stack_count,
                wrapped,
                gift_creator: Guid::new(gift_creator),
                enchantment,
                socket_enchantments,
                item_creator: Guid::new(item_creator),
                spell_charges,
                suffix_factor,
                random_property_id,
                lock_id,
                max_durability,
                durability,
            },
        )
}

fn structured_trade_update_strategy() -> impl Strategy<Value = SmsgTradeStatusExtended> {
    (
        any::<u8>(),
        any::<u32>(),
        any::<u32>(),
        any::<u32>(),
        any::<u32>(),
        any::<u32>(),
        collection::vec(structured_trade_item_strategy(), 0..13),
    )
        .prop_map(
            |(side, trade_id, client_state_index, state_index, money, enchant_spell, items)| {
                SmsgTradeStatusExtended {
                    update: TradeUpdate {
                        side,
                        trade_id,
                        client_state_index,
                        state_index,
                        money,
                        enchant_spell,
                        items,
                    },
                }
            },
        )
}

#[test]
fn extended_trade_update_literals_cover_empty_and_unequal_nested_records() {
    assert_eq!(TradeItem::ENCODED_BODY_LEN, 73);
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_037/trade-update-empty-items.hex"
    ));
    let empty = SmsgTradeStatusExtended {
        update: TradeUpdate {
            side: 0,
            trade_id: 1,
            client_state_index: 2,
            state_index: 3,
            money: 4,
            enchant_spell: 5,
            items: Vec::new(),
        },
    };
    assert_eq!(
        SmsgTradeStatusExtended::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.encoded_body_len().unwrap(), 21);
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);

    let one_bytes = fixture(include_str!(
        "fixtures/spec_037/trade-update-one-item-raw-fields.hex"
    ));
    let one = SmsgTradeStatusExtended {
        update: TradeUpdate {
            side: 0xFE,
            trade_id: 0x1122_3344,
            client_state_index: 0x5566_7788,
            state_index: 0x99AA_BBCC,
            money: 0x1020_3040,
            enchant_spell: 0xA1B2_C3D4,
            items: vec![first_trade_item()],
        },
    };
    assert_eq!(
        SmsgTradeStatusExtended::decode_body(&one_bytes).unwrap(),
        one
    );
    assert_eq!(one.encoded_body_len().unwrap(), 94);
    assert_eq!(one.encode_body().unwrap(), one_bytes);

    let two_bytes = fixture(include_str!(
        "fixtures/spec_037/trade-update-two-items-raw-fields.hex"
    ));
    let two = SmsgTradeStatusExtended {
        update: TradeUpdate {
            side: 0xFE,
            trade_id: 0x1122_3344,
            client_state_index: 0x5566_7788,
            state_index: 0x99AA_BBCC,
            money: 0x1020_3040,
            enchant_spell: 0xA1B2_C3D4,
            items: vec![first_trade_item(), second_trade_item()],
        },
    };
    assert_eq!(
        SmsgTradeStatusExtended::decode_body(&two_bytes).unwrap(),
        two
    );
    assert_eq!(two.encoded_body_len().unwrap(), 167);
    assert_eq!(two.encode_body().unwrap(), two_bytes);
}

#[test]
fn extended_update_prefix_and_record_boundaries_are_checked_before_iteration() {
    let bytes = fixture(include_str!(
        "fixtures/spec_037/trade-update-two-items-raw-fields.hex"
    ));
    for end in 0..21 {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            SmsgTradeStatusExtended::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }

    let zero_items = bytes.get(..21).unwrap();
    let empty = SmsgTradeStatusExtended::decode_body(zero_items).unwrap();
    assert_eq!(empty.update.items, Vec::<TradeItem>::new());
    for end in 22..94 {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            matches!(
                SmsgTradeStatusExtended::decode_body(prefix),
                Err(TradeError::PartialItemRecord {
                    record_width: 73,
                    ..
                })
            ),
            "partial first record at {end}"
        );
    }

    let one_item = bytes.get(..94).unwrap();
    let decoded_one = SmsgTradeStatusExtended::decode_body(one_item).unwrap();
    assert_eq!(decoded_one.update.items.len(), 1);
    for end in 95..167 {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            matches!(
                SmsgTradeStatusExtended::decode_body(prefix),
                Err(TradeError::PartialItemRecord {
                    record_width: 73,
                    ..
                })
            ),
            "partial second record at {end}"
        );
    }

    let partial = fixture(include_str!(
        "fixtures/spec_037/trade-update-partial-record.hex"
    ));
    assert!(matches!(
        SmsgTradeStatusExtended::decode_body(&partial),
        Err(TradeError::PartialItemRecord {
            remaining: 1,
            record_width: 73
        })
    ));

    let mut more_than_seven = two_item_update();
    more_than_seven.update.items = vec![first_trade_item(); 8];
    let expanded = more_than_seven.encode_body().unwrap();
    assert_eq!(expanded.len(), 605);
    assert_eq!(
        SmsgTradeStatusExtended::decode_body(&expanded).unwrap(),
        more_than_seven
    );
}

fn two_item_update() -> SmsgTradeStatusExtended {
    SmsgTradeStatusExtended {
        update: TradeUpdate {
            side: 1,
            trade_id: 1,
            client_state_index: 2,
            state_index: 3,
            money: 4,
            enchant_spell: 5,
            items: vec![first_trade_item(), second_trade_item()],
        },
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "successful decoder outputs must remain exactly re-encodable"
)]
fn check_round_trip<T: std::fmt::Debug + PartialEq>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, TradeError>,
    encode: fn(&T) -> Result<Vec<u8>, TradeError>,
) {
    if let Ok(value) = decode(input) {
        let encoded = encode(&value).unwrap();
        assert_eq!(encoded, input);
        assert_eq!(decode(&encoded).unwrap(), value);
    }
}

proptest! {
    #[test]
    fn arbitrary_trade_bodies_do_not_panic_and_successful_values_round_trip(
        bytes in collection::vec(any::<u8>(), 0..256)
    ) {
        check_round_trip(&bytes, CmsgInitiateTrade::decode_body, CmsgInitiateTrade::encode_body);
        check_round_trip(&bytes, CmsgBeginTrade::decode_body, CmsgBeginTrade::encode_body);
        check_round_trip(&bytes, CmsgBusyTrade::decode_body, CmsgBusyTrade::encode_body);
        check_round_trip(&bytes, CmsgIgnoreTrade::decode_body, CmsgIgnoreTrade::encode_body);
        check_round_trip(&bytes, CmsgAcceptTrade::decode_body, CmsgAcceptTrade::encode_body);
        check_round_trip(&bytes, CmsgUnacceptTrade::decode_body, CmsgUnacceptTrade::encode_body);
        check_round_trip(&bytes, CmsgCancelTrade::decode_body, CmsgCancelTrade::encode_body);
        check_round_trip(&bytes, CmsgSetTradeItem::decode_body, CmsgSetTradeItem::encode_body);
        check_round_trip(&bytes, CmsgClearTradeItem::decode_body, CmsgClearTradeItem::encode_body);
        check_round_trip(&bytes, CmsgSetTradeGold::decode_body, CmsgSetTradeGold::encode_body);
        check_round_trip(&bytes, SmsgTradeStatus::decode_body, SmsgTradeStatus::encode_body);
        check_round_trip(&bytes, SmsgTradeStatusExtended::decode_body, SmsgTradeStatusExtended::encode_body);
    }

    #[test]
    fn structured_trade_updates_round_trip_with_exact_derived_lengths(
        message in structured_trade_update_strategy()
    ) {
        let encoded = message.encode_body().unwrap();
        prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
        prop_assert_eq!(SmsgTradeStatusExtended::decode_body(&encoded).unwrap(), message);
    }
}
