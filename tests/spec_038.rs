//! SPEC-038 auction body byte-compatibility regressions.

use proptest::prelude::any;
use proptest::{collection, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid};
use wrath_protocol::world::messages::auction::{
    AUCTION_ENTRY_WIRE_SIZE, AuctionCommandResult, AuctionEnchantment, AuctionEntry, AuctionError,
    AuctionSearchFilters, AuctionSort, CmsgAuctionHello, CmsgAuctionListBidderItems,
    CmsgAuctionListItems, CmsgAuctionListOwnerItems, CmsgAuctionListPendingSales,
    CmsgAuctionPlaceBid, PendingAuctionSale, SmsgAuctionBidderListResult,
    SmsgAuctionBidderNotification, SmsgAuctionCommandResult, SmsgAuctionHello,
    SmsgAuctionListPendingSales, SmsgAuctionListResult, SmsgAuctionOwnerListResult,
    SmsgAuctionOwnerNotification, SmsgAuctionRemovedNotification,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

#[expect(
    clippy::expect_used,
    reason = "explicitly selected checked-in fixture files contain valid hex octets"
)]
fn fixture(id: &str) -> Vec<u8> {
    let literal = match id {
        "S038-0255-CS-HELLO-READ" => include_str!("fixtures/spec_038/S038-0255-CS-HELLO-READ.hex"),
        "S038-0255-SC-HELLO-READ" => include_str!("fixtures/spec_038/S038-0255-SC-HELLO-READ.hex"),
        "S038-0258-CS-SEARCH-FILTERS-READ" => {
            include_str!("fixtures/spec_038/S038-0258-CS-SEARCH-FILTERS-READ.hex")
        }
        "S038-0258-CS-SEARCH-ZERO-SORT-READ" => {
            include_str!("fixtures/spec_038/S038-0258-CS-SEARCH-ZERO-SORT-READ.hex")
        }
        "S038-0258-CS-SEARCH-MAX-SORT-READ" => {
            include_str!("fixtures/spec_038/S038-0258-CS-SEARCH-MAX-SORT-READ.hex")
        }
        "S038-0259-CS-OWNER-LIST-READ" => {
            include_str!("fixtures/spec_038/S038-0259-CS-OWNER-LIST-READ.hex")
        }
        "S038-025A-CS-PLACE-BID-READ" => {
            include_str!("fixtures/spec_038/S038-025A-CS-PLACE-BID-READ.hex")
        }
        "S038-025B-SC-SUCCESS-BID-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-SUCCESS-BID-READ.hex")
        }
        "S038-025B-SC-SUCCESS-OTHER-ACTION-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-SUCCESS-OTHER-ACTION-READ.hex")
        }
        "S038-025B-SC-INVENTORY-ERROR-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-INVENTORY-ERROR-READ.hex")
        }
        "S038-025B-SC-HIGHER-BID-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-HIGHER-BID-READ.hex")
        }
        "S038-025B-SC-SELECTOR-6-NO-TAIL-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-SELECTOR-6-NO-TAIL-READ.hex")
        }
        "S038-025B-SC-UNKNOWN-RESULT-READ" => {
            include_str!("fixtures/spec_038/S038-025B-SC-UNKNOWN-RESULT-READ.hex")
        }
        "S038-025C-SC-EMPTY-LIST-READ" => {
            include_str!("fixtures/spec_038/S038-025C-SC-EMPTY-LIST-READ.hex")
        }
        "S038-025C-SC-TWO-RECORDS-READ" => {
            include_str!("fixtures/spec_038/S038-025C-SC-TWO-RECORDS-READ.hex")
        }
        "S038-025D-SC-EMPTY-LIST-READ" => {
            include_str!("fixtures/spec_038/S038-025D-SC-EMPTY-LIST-READ.hex")
        }
        "S038-025D-SC-TWO-RECORDS-READ" => {
            include_str!("fixtures/spec_038/S038-025D-SC-TWO-RECORDS-READ.hex")
        }
        "S038-0265-SC-EMPTY-LIST-READ" => {
            include_str!("fixtures/spec_038/S038-0265-SC-EMPTY-LIST-READ.hex")
        }
        "S038-0265-SC-TWO-RECORDS-READ" => {
            include_str!("fixtures/spec_038/S038-0265-SC-TWO-RECORDS-READ.hex")
        }
        "S038-0264-CS-BIDDER-LIST-READ" => {
            include_str!("fixtures/spec_038/S038-0264-CS-BIDDER-LIST-READ.hex")
        }
        "S038-0264-CS-BIDDER-LIST-ZERO-COUNT-READ" => {
            include_str!("fixtures/spec_038/S038-0264-CS-BIDDER-LIST-ZERO-COUNT-READ.hex")
        }
        "S038-025E-SC-BIDDER-NOTIFICATION-READ" => {
            include_str!("fixtures/spec_038/S038-025E-SC-BIDDER-NOTIFICATION-READ.hex")
        }
        "S038-025F-SC-OWNER-NOTIFICATION-READ" => {
            include_str!("fixtures/spec_038/S038-025F-SC-OWNER-NOTIFICATION-READ.hex")
        }
        "S038-028D-SC-REMOVED-NOTIFICATION-READ" => {
            include_str!("fixtures/spec_038/S038-028D-SC-REMOVED-NOTIFICATION-READ.hex")
        }
        "S038-048F-CS-PENDING-SALES-REQUEST-READ" => {
            include_str!("fixtures/spec_038/S038-048F-CS-PENDING-SALES-REQUEST-READ.hex")
        }
        "S038-0490-SC-EMPTY-PENDING-SALES-READ" => {
            include_str!("fixtures/spec_038/S038-0490-SC-EMPTY-PENDING-SALES-READ.hex")
        }
        "S038-0490-SC-ONE-PENDING-SALE-READ" => {
            include_str!("fixtures/spec_038/S038-0490-SC-ONE-PENDING-SALE-READ.hex")
        }
        "S038-0490-SC-MAX-STRINGS-READ" => {
            include_str!("fixtures/spec_038/S038-0490-SC-MAX-STRINGS-READ.hex")
        }
        _ => return Vec::new(),
    };
    literal
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture token is a hex octet"))
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed fixture IDs and strict prefixes are controlled test data"
)]
fn assert_body<T: std::fmt::Debug + PartialEq>(
    fixture_name: &str,
    expected: &T,
    expected_len: usize,
    decode: fn(&[u8]) -> Result<T, AuctionError>,
    encode: fn(&T) -> Result<Vec<u8>, AuctionError>,
) {
    let bytes = fixture(fixture_name);
    assert_eq!(bytes.len(), expected_len, "{fixture_name} fixture width");
    let decoded = decode(&bytes).unwrap();
    assert_eq!(&decoded, expected, "{fixture_name} decoded fields");
    assert_eq!(
        encode(expected).unwrap(),
        bytes,
        "{fixture_name} output bytes"
    );

    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| matches!(error, AuctionError::Read(_))),
            "{fixture_name} prefix {end}"
        );
    }

    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(AuctionError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn filters() -> AuctionSearchFilters {
    AuctionSearchFilters {
        minimum_level: 0x10,
        maximum_level: 0x20,
        auction_slot_id: 0x0102_0304,
        auction_main_category: 0x1112_1314,
        auction_sub_category: 0x2122_2324,
        auction_quality: 0x3132_3334,
        usable: 0x7F,
        is_full: 0x80,
    }
}

fn auction_one() -> AuctionEntry {
    AuctionEntry {
        auction_id: 0x0102_0304,
        item_id: 0x1112_1314,
        enchantments: [
            AuctionEnchantment {
                id: 0x100,
                duration: 0x200,
                charges: 0x300,
            },
            AuctionEnchantment {
                id: 0x101,
                duration: 0x201,
                charges: 0x301,
            },
            AuctionEnchantment {
                id: 0x102,
                duration: 0x202,
                charges: 0x302,
            },
            AuctionEnchantment {
                id: 0x103,
                duration: 0x203,
                charges: 0x303,
            },
            AuctionEnchantment {
                id: 0x104,
                duration: 0x204,
                charges: 0x304,
            },
            AuctionEnchantment {
                id: 0x105,
                duration: 0x205,
                charges: 0x305,
            },
            AuctionEnchantment {
                id: 0x106,
                duration: 0x206,
                charges: 0x306,
            },
        ],
        item_random_property_id: 0x400,
        item_suffix_factor: 0x500,
        item_count: 0x600,
        item_charges: 0x700,
        item_flags: 0x800,
        owner: Guid::new(0x0807_0605_0403_0201),
        start_bid: 0x9192_9394,
        minimum_bid: 0xA1A2_A3A4,
        buyout_amount: 0xB1B2_B3B4,
        time_left_ms: 0xC1C2_C3C4,
        highest_bidder: Guid::new(0x1817_1615_1413_1211),
        highest_bid: 0xD1D2_D3D4,
    }
}

fn auction_two() -> AuctionEntry {
    AuctionEntry {
        auction_id: 0x0A0B_0C0D,
        item_id: 0x1A1B_1C1D,
        enchantments: [
            AuctionEnchantment {
                id: 0x400,
                duration: 0x500,
                charges: 0x600,
            },
            AuctionEnchantment {
                id: 0x401,
                duration: 0x501,
                charges: 0x601,
            },
            AuctionEnchantment {
                id: 0x402,
                duration: 0x502,
                charges: 0x602,
            },
            AuctionEnchantment {
                id: 0x403,
                duration: 0x503,
                charges: 0x603,
            },
            AuctionEnchantment {
                id: 0x404,
                duration: 0x504,
                charges: 0x604,
            },
            AuctionEnchantment {
                id: 0x405,
                duration: 0x505,
                charges: 0x605,
            },
            AuctionEnchantment {
                id: 0x406,
                duration: 0x506,
                charges: 0x606,
            },
        ],
        item_random_property_id: 0x700,
        item_suffix_factor: 0x800,
        item_count: 0x900,
        item_charges: 0xA00,
        item_flags: 0xB00,
        owner: Guid::new(0x2827_2625_2423_2221),
        start_bid: 0x0404_0404,
        minimum_bid: 0x0505_0505,
        buyout_amount: 0x0606_0606,
        time_left_ms: 0x0707_0707,
        highest_bidder: Guid::new(0x3837_3635_3433_3231),
        highest_bid: 0x0808_0808,
    }
}

fn list_entries() -> Vec<AuctionEntry> {
    vec![auction_one(), auction_two()]
}

#[test]
fn reviewed_opcode_rows_have_implemented_native_directions() {
    let client_opcodes: [u32; 6] = [
        CmsgAuctionHello::OPCODE,
        CmsgAuctionListItems::OPCODE,
        CmsgAuctionListOwnerItems::OPCODE,
        CmsgAuctionPlaceBid::OPCODE,
        CmsgAuctionListBidderItems::OPCODE,
        CmsgAuctionListPendingSales::OPCODE,
    ];
    let server_opcodes: [u16; 9] = [
        SmsgAuctionHello::OPCODE,
        SmsgAuctionCommandResult::OPCODE,
        SmsgAuctionListResult::OPCODE,
        SmsgAuctionOwnerListResult::OPCODE,
        SmsgAuctionBidderNotification::OPCODE,
        SmsgAuctionOwnerNotification::OPCODE,
        SmsgAuctionBidderListResult::OPCODE,
        SmsgAuctionRemovedNotification::OPCODE,
        SmsgAuctionListPendingSales::OPCODE,
    ];
    for opcode in client_opcodes {
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented,
            "client {opcode:#06X}"
        );
    }
    for opcode in server_opcodes {
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented,
            "server {opcode:#06X}"
        );
    }

    let auction_rows: [u16; 14] = [
        0x0255, 0x0258, 0x0259, 0x025A, 0x025B, 0x025C, 0x025D, 0x025E, 0x025F, 0x0264, 0x0265,
        0x028D, 0x048F, 0x0490,
    ];
    for opcode in auction_rows {
        assert_eq!(
            opcode_info(u32::from(opcode)).unwrap().codec_status(),
            CodecStatus::Implemented
        );
    }
    assert_eq!(AUCTION_ENTRY_WIRE_SIZE, 148);
    assert_eq!(CmsgAuctionHello::OPCODE, 0x0255);
    assert_eq!(CmsgAuctionListItems::OPCODE, 0x0258);
    assert_eq!(CmsgAuctionListOwnerItems::OPCODE, 0x0259);
    assert_eq!(CmsgAuctionPlaceBid::OPCODE, 0x025A);
    assert_eq!(SmsgAuctionCommandResult::OPCODE, 0x025B);
    assert_eq!(SmsgAuctionListResult::OPCODE, 0x025C);
    assert_eq!(SmsgAuctionOwnerListResult::OPCODE, 0x025D);
    assert_eq!(SmsgAuctionBidderNotification::OPCODE, 0x025E);
    assert_eq!(SmsgAuctionOwnerNotification::OPCODE, 0x025F);
    assert_eq!(CmsgAuctionListBidderItems::OPCODE, 0x0264);
    assert_eq!(SmsgAuctionBidderListResult::OPCODE, 0x0265);
    assert_eq!(SmsgAuctionRemovedNotification::OPCODE, 0x028D);
    assert_eq!(CmsgAuctionListPendingSales::OPCODE, 0x048F);
    assert_eq!(SmsgAuctionListPendingSales::OPCODE, 0x0490);
}

#[test]
fn hello_bodies_match_independent_client_and_server_literals() {
    assert_body(
        "S038-0255-CS-HELLO-READ",
        &CmsgAuctionHello {
            auctioneer: Guid::new(0x0807_0605_0403_0201),
        },
        8,
        CmsgAuctionHello::decode_body,
        CmsgAuctionHello::encode_body,
    );
    assert_body(
        "S038-0255-SC-HELLO-READ",
        &SmsgAuctionHello {
            auctioneer: Guid::new(0x0807_0605_0403_0201),
            auction_house: 0x1122_3344,
            auction_house_enabled: 0xA5,
        },
        13,
        SmsgAuctionHello::decode_body,
        SmsgAuctionHello::encode_body,
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture expectations use validated auction-search constructors"
)]
fn search_filter_and_zero_sort_fixtures() {
    let expected = CmsgAuctionListItems::try_new(
        Guid::new(0x0807_0605_0403_0201),
        0x1122_3344,
        b"ore".to_vec(),
        filters(),
        vec![
            AuctionSort {
                column: 0xA1,
                reversed: 0x02,
            },
            AuctionSort {
                column: 0xB3,
                reversed: 0xFF,
            },
        ],
    )
    .unwrap();
    assert_body(
        "S038-0258-CS-SEARCH-FILTERS-READ",
        &expected,
        41,
        CmsgAuctionListItems::decode_body,
        CmsgAuctionListItems::encode_body,
    );
    assert_eq!(expected.encoded_body_len().unwrap(), 41);

    let empty = CmsgAuctionListItems::try_new(
        Guid::new(1),
        0,
        Vec::new(),
        AuctionSearchFilters {
            minimum_level: 0,
            maximum_level: 0,
            auction_slot_id: 0,
            auction_main_category: 0,
            auction_sub_category: 0,
            auction_quality: 0,
            usable: 0,
            is_full: 0,
        },
        Vec::new(),
    )
    .unwrap();
    assert_body(
        "S038-0258-CS-SEARCH-ZERO-SORT-READ",
        &empty,
        34,
        CmsgAuctionListItems::decode_body,
        CmsgAuctionListItems::encode_body,
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "explicit maximum-sort message exercises validated constructor"
)]
fn maximum_sort_search_request() -> CmsgAuctionListItems {
    CmsgAuctionListItems::try_new(
        Guid::new(2),
        3,
        Vec::new(),
        AuctionSearchFilters {
            minimum_level: 1,
            maximum_level: 2,
            auction_slot_id: 3,
            auction_main_category: 4,
            auction_sub_category: 5,
            auction_quality: 6,
            usable: 7,
            is_full: 8,
        },
        vec![
            AuctionSort {
                column: 0,
                reversed: 0xFF,
            },
            AuctionSort {
                column: 1,
                reversed: 0xFE,
            },
            AuctionSort {
                column: 2,
                reversed: 0xFD,
            },
            AuctionSort {
                column: 3,
                reversed: 0xFC,
            },
            AuctionSort {
                column: 4,
                reversed: 0xFB,
            },
            AuctionSort {
                column: 5,
                reversed: 0xFA,
            },
            AuctionSort {
                column: 6,
                reversed: 0xF9,
            },
            AuctionSort {
                column: 7,
                reversed: 0xF8,
            },
            AuctionSort {
                column: 8,
                reversed: 0xF7,
            },
            AuctionSort {
                column: 9,
                reversed: 0xF6,
            },
            AuctionSort {
                column: 10,
                reversed: 0xF5,
            },
            AuctionSort {
                column: 11,
                reversed: 0xF4,
            },
        ],
    )
    .unwrap()
}

#[test]
fn list_search_preserves_raw_filters_strings_and_sort_order() {
    search_filter_and_zero_sort_fixtures();
    let maximum = maximum_sort_search_request();
    assert_body(
        "S038-0258-CS-SEARCH-MAX-SORT-READ",
        &maximum,
        58,
        CmsgAuctionListItems::decode_body,
        CmsgAuctionListItems::encode_body,
    );
    assert_eq!(maximum.sorted_auctions().len(), 12);
    assert_eq!(maximum.encoded_body_len().unwrap(), 58);
    assert!(matches!(
        CmsgAuctionListItems::try_new(
            Guid::new(0),
            0,
            Vec::new(),
            filters(),
            vec![
                AuctionSort {
                    column: 0,
                    reversed: 0
                };
                13
            ],
        ),
        Err(AuctionError::CountOutOfRange {
            count: 13,
            maximum: 12,
            ..
        })
    ));
    let mut over_limit = fixture("S038-0258-CS-SEARCH-ZERO-SORT-READ");
    *over_limit.get_mut(33).unwrap() = 13;
    assert!(matches!(
        CmsgAuctionListItems::decode_body(&over_limit),
        Err(AuctionError::CountOutOfRange {
            count: 13,
            maximum: 12,
            ..
        })
    ));
    assert!(matches!(
        CmsgAuctionListItems::try_new(
            Guid::new(0),
            0,
            b"bad\0name".to_vec(),
            filters(),
            Vec::new(),
        ),
        Err(AuctionError::EmbeddedNul { .. })
    ));
}

#[test]
fn owner_bidder_and_pending_requests_match_client_literals() {
    assert_body(
        "S038-0259-CS-OWNER-LIST-READ",
        &CmsgAuctionListOwnerItems {
            auctioneer: Guid::new(0x0807_0605_0403_0201),
            list_start_item: 0xAABB_CCDD,
        },
        12,
        CmsgAuctionListOwnerItems::decode_body,
        CmsgAuctionListOwnerItems::encode_body,
    );
    assert_body(
        "S038-025A-CS-PLACE-BID-READ",
        &CmsgAuctionPlaceBid {
            auctioneer: Guid::new(0x0807_0605_0403_0201),
            auction_id: 0x1122_3344,
            price: 0x5566_7788,
        },
        16,
        CmsgAuctionPlaceBid::decode_body,
        CmsgAuctionPlaceBid::encode_body,
    );
    let bidder = CmsgAuctionListBidderItems {
        auctioneer: Guid::new(0x0807_0605_0403_0201),
        start_from_page: 0x1122_3344,
        outbid_item_ids: vec![0x5566_7788, 0x99AA_BBCC],
    };
    assert_body(
        "S038-0264-CS-BIDDER-LIST-READ",
        &bidder,
        24,
        CmsgAuctionListBidderItems::decode_body,
        CmsgAuctionListBidderItems::encode_body,
    );
    assert_eq!(bidder.encoded_body_len().unwrap(), 24);
    assert_body(
        "S038-0264-CS-BIDDER-LIST-ZERO-COUNT-READ",
        &CmsgAuctionListBidderItems {
            auctioneer: Guid::new(0x8877_6655_4433_2211),
            start_from_page: 0xAABB_CCDD,
            outbid_item_ids: Vec::new(),
        },
        16,
        CmsgAuctionListBidderItems::decode_body,
        CmsgAuctionListBidderItems::encode_body,
    );
    assert_body(
        "S038-048F-CS-PENDING-SALES-REQUEST-READ",
        &CmsgAuctionListPendingSales {
            auctioneer: Guid::new(0x8877_6655_4433_2211),
        },
        8,
        CmsgAuctionListPendingSales::decode_body,
        CmsgAuctionListPendingSales::encode_body,
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "selected command-result fixture values satisfy validated selector invariants"
)]
fn command_result_fixtures() {
    let cases = [
        (
            "S038-025B-SC-SUCCESS-BID-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                2,
                AuctionCommandResult::Success {
                    minimum_increment: Some(0xAABB_CCDD),
                },
            )
            .unwrap(),
            16,
        ),
        (
            "S038-025B-SC-SUCCESS-OTHER-ACTION-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                1,
                AuctionCommandResult::Success {
                    minimum_increment: None,
                },
            )
            .unwrap(),
            12,
        ),
        (
            "S038-025B-SC-INVENTORY-ERROR-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                2,
                AuctionCommandResult::InventoryError {
                    inventory_result: 0x5566_7788,
                },
            )
            .unwrap(),
            16,
        ),
        (
            "S038-025B-SC-HIGHER-BID-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                2,
                AuctionCommandResult::HigherBid {
                    bidder: Guid::new(0x0807_0605_0403_0201),
                    bid: 0x1122_3344,
                    minimum_increment: 0x5566_7788,
                },
            )
            .unwrap(),
            28,
        ),
        (
            "S038-025B-SC-SELECTOR-6-NO-TAIL-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                2,
                AuctionCommandResult::Other { code: 6 },
            )
            .unwrap(),
            12,
        ),
        (
            "S038-025B-SC-UNKNOWN-RESULT-READ",
            SmsgAuctionCommandResult::try_new(
                0x0102_0304,
                3,
                AuctionCommandResult::Other { code: 0xDEAD_BEEF },
            )
            .unwrap(),
            12,
        ),
    ];
    for (fixture_name, expected, length) in cases {
        assert_body(
            fixture_name,
            &expected,
            length,
            SmsgAuctionCommandResult::decode_body,
            SmsgAuctionCommandResult::encode_body,
        );
        assert_eq!(expected.encoded_body_len().unwrap(), length);
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "selector and action matrix values are constructed to satisfy native branches"
)]
fn command_result_native_selector_matrix() {
    for code in [2, 3, 4, 7, 8, 9, 10, 11, 12, 13, 14, u32::MAX] {
        let expected =
            SmsgAuctionCommandResult::try_new(0x0102_0304, 2, AuctionCommandResult::Other { code })
                .unwrap();
        let mut bytes = Vec::from(0x0102_0304_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u32.to_le_bytes());
        bytes.extend_from_slice(&code.to_le_bytes());
        assert_eq!(
            SmsgAuctionCommandResult::decode_body(&bytes).unwrap(),
            expected
        );
        assert_eq!(expected.encode_body().unwrap(), bytes);
        assert_eq!(expected.encoded_body_len().unwrap(), 12);
    }
    for action in [0, 3, u32::MAX] {
        let expected = SmsgAuctionCommandResult::try_new(
            0x0102_0304,
            action,
            AuctionCommandResult::Success {
                minimum_increment: None,
            },
        )
        .unwrap();
        let mut bytes = Vec::from(0x0102_0304_u32.to_le_bytes());
        bytes.extend_from_slice(&action.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        assert_eq!(
            SmsgAuctionCommandResult::decode_body(&bytes).unwrap(),
            expected
        );
        assert_eq!(expected.encode_body().unwrap(), bytes);
    }
}

#[test]
fn command_result_selector_branches_match_native_reads() {
    command_result_fixtures();
    command_result_native_selector_matrix();
    assert!(matches!(
        SmsgAuctionCommandResult::try_new(
            1,
            2,
            AuctionCommandResult::Success {
                minimum_increment: None
            },
        ),
        Err(AuctionError::CommandResultMismatch {
            action: 2,
            result: 0
        })
    ));
    assert!(matches!(
        SmsgAuctionCommandResult::try_new(1, 0, AuctionCommandResult::Other { code: 5 }),
        Err(AuctionError::CommandResultMismatch { result: 5, .. })
    ));
}

#[test]
fn all_three_auction_lists_match_empty_and_two_entry_literals() {
    let empty = SmsgAuctionListResult {
        auctions: Vec::new(),
        total_amount_of_auctions: 0,
        auction_search_delay_ms: 0,
    };
    assert_body(
        "S038-025C-SC-EMPTY-LIST-READ",
        &empty,
        12,
        SmsgAuctionListResult::decode_body,
        SmsgAuctionListResult::encode_body,
    );
    let two = SmsgAuctionListResult {
        auctions: list_entries(),
        total_amount_of_auctions: 0x1000_0003,
        auction_search_delay_ms: 0xAABB_CCDD,
    };
    assert_body(
        "S038-025C-SC-TWO-RECORDS-READ",
        &two,
        308,
        SmsgAuctionListResult::decode_body,
        SmsgAuctionListResult::encode_body,
    );
    assert_eq!(two.encoded_body_len().unwrap(), 308);

    let owner_empty = SmsgAuctionOwnerListResult {
        auctions: Vec::new(),
        total_amount_of_auctions: 0,
        auction_search_delay_ms: 0,
    };
    assert_body(
        "S038-025D-SC-EMPTY-LIST-READ",
        &owner_empty,
        12,
        SmsgAuctionOwnerListResult::decode_body,
        SmsgAuctionOwnerListResult::encode_body,
    );
    let owner_two = SmsgAuctionOwnerListResult {
        auctions: list_entries(),
        total_amount_of_auctions: 0x1000_0003,
        auction_search_delay_ms: 0xAABB_CCDD,
    };
    assert_body(
        "S038-025D-SC-TWO-RECORDS-READ",
        &owner_two,
        308,
        SmsgAuctionOwnerListResult::decode_body,
        SmsgAuctionOwnerListResult::encode_body,
    );

    let bidder_empty = SmsgAuctionBidderListResult {
        auctions: Vec::new(),
        total_amount_of_auctions: 0,
        auction_search_delay_ms: 0,
    };
    assert_body(
        "S038-0265-SC-EMPTY-LIST-READ",
        &bidder_empty,
        12,
        SmsgAuctionBidderListResult::decode_body,
        SmsgAuctionBidderListResult::encode_body,
    );
    let bidder_two = SmsgAuctionBidderListResult {
        auctions: list_entries(),
        total_amount_of_auctions: 0x1000_0003,
        auction_search_delay_ms: 0xAABB_CCDD,
    };
    assert_body(
        "S038-0265-SC-TWO-RECORDS-READ",
        &bidder_two,
        308,
        SmsgAuctionBidderListResult::decode_body,
        SmsgAuctionBidderListResult::encode_body,
    );
}

#[test]
fn notifications_and_removed_records_match_native_field_order() {
    assert_body(
        "S038-025E-SC-BIDDER-NOTIFICATION-READ",
        &SmsgAuctionBidderNotification {
            auction_house: 1,
            auction_id: 0x1122_3344,
            bidder: Guid::new(0x0807_0605_0403_0201),
            bid_sum: 0x5566_7788,
            minimum_increment: 0x99AA_BBCC,
            item_template: 0xDDEE_FF00,
            item_random_property_id: 0x1234_5678,
        },
        32,
        SmsgAuctionBidderNotification::decode_body,
        SmsgAuctionBidderNotification::encode_body,
    );
    assert_body(
        "S038-025F-SC-OWNER-NOTIFICATION-READ",
        &SmsgAuctionOwnerNotification {
            auction_id: 0x0102_0304,
            bid: 0x1122_3344,
            auction_out_bid: 0x5566_7788,
            bidder: Guid::new(0x0807_0605_0403_0201),
            item_id: 0x99AA_BBCC,
            item_random_property_id: 0xDDEE_FF00,
            time_left_bits: F32Bits::from_bits(0x7FC0_1234),
        },
        32,
        SmsgAuctionOwnerNotification::decode_body,
        SmsgAuctionOwnerNotification::encode_body,
    );
    assert_body(
        "S038-028D-SC-REMOVED-NOTIFICATION-READ",
        &SmsgAuctionRemovedNotification {
            auction_id: 0x0102_0304,
            item_template: 0x1122_3344,
            random_property_id: 0x5566_7788,
        },
        12,
        SmsgAuctionRemovedNotification::decode_body,
        SmsgAuctionRemovedNotification::encode_body,
    );
}

#[test]
fn pending_sales_preserve_strings_raw_words_and_float_bits() {
    let empty = SmsgAuctionListPendingSales {
        pending_sales: Vec::new(),
    };
    assert_body(
        "S038-0490-SC-EMPTY-PENDING-SALES-READ",
        &empty,
        4,
        SmsgAuctionListPendingSales::decode_body,
        SmsgAuctionListPendingSales::encode_body,
    );
    let sale = PendingAuctionSale::try_new(
        b"1:2:3:4:5".to_vec(),
        b"0123456789ABCDEF:3:4:5:6".to_vec(),
        0x1122_3344,
        0x5566_7788,
        F32Bits::from_bits(0x7FC0_1234),
    )
    .unwrap();
    let one = SmsgAuctionListPendingSales {
        pending_sales: vec![sale],
    };
    assert_body(
        "S038-0490-SC-ONE-PENDING-SALE-READ",
        &one,
        51,
        SmsgAuctionListPendingSales::decode_body,
        SmsgAuctionListPendingSales::encode_body,
    );
    assert_eq!(one.encoded_body_len().unwrap(), 51);
    assert!(matches!(
        PendingAuctionSale::try_new(b"x\0y".to_vec(), Vec::new(), 0, 0, F32Bits::from_bits(0)),
        Err(AuctionError::EmbeddedNul { .. })
    ));

    let maximum_sale = PendingAuctionSale::try_new(
        vec![b'I'; 255],
        vec![b'B'; 255],
        0x1122_3344,
        0x5566_7788,
        F32Bits::from_bits(0x7FC0_1234),
    )
    .unwrap();
    let maximum = SmsgAuctionListPendingSales {
        pending_sales: vec![maximum_sale],
    };
    assert_body(
        "S038-0490-SC-MAX-STRINGS-READ",
        &maximum,
        528,
        SmsgAuctionListPendingSales::decode_body,
        SmsgAuctionListPendingSales::encode_body,
    );

    for (item_data, bid_data, field) in [
        (vec![b'I'; 256], Vec::new(), "pending_sale.item_data"),
        (Vec::new(), vec![b'B'; 256], "pending_sale.bid_data"),
    ] {
        assert!(matches!(
            PendingAuctionSale::try_new(item_data, bid_data, 0, 0, F32Bits::from_bits(0)),
            Err(AuctionError::StringTooLong {
                field: actual_field,
                length: 256,
                maximum: 255,
            }) if actual_field == field
        ));
    }

    let mut item_too_long = 1_u32.to_le_bytes().to_vec();
    item_too_long.extend_from_slice(&[b'I'; 256]);
    item_too_long.push(0);
    assert!(matches!(
        SmsgAuctionListPendingSales::decode_body(&item_too_long),
        Err(AuctionError::StringTooLong {
            field: "pending_sale.item_data",
            length: 256,
            maximum: 255,
        })
    ));

    let mut bid_too_long = 1_u32.to_le_bytes().to_vec();
    bid_too_long.extend_from_slice(&[0]);
    bid_too_long.extend_from_slice(&[b'B'; 256]);
    bid_too_long.push(0);
    bid_too_long.extend_from_slice(&[0; 12]);
    assert!(matches!(
        SmsgAuctionListPendingSales::decode_body(&bid_too_long),
        Err(AuctionError::StringTooLong {
            field: "pending_sale.bid_data",
            length: 256,
            maximum: 255,
        })
    ));
}

#[test]
fn counted_truncation_is_rejected_before_large_reserve_and_trailing_is_rejected() {
    let huge = [0xFF; 4];
    let mut list_count = huge.to_vec();
    list_count.extend_from_slice(&[0; 8]);
    assert!(matches!(
        SmsgAuctionListResult::decode_body(&list_count),
        Err(AuctionError::Read(ReadError::Truncated { .. }))
    ));
    let mut bidder_count = vec![0; 16];
    bidder_count.get_mut(12..16).unwrap().copy_from_slice(&huge);
    assert!(matches!(
        CmsgAuctionListBidderItems::decode_body(&bidder_count),
        Err(AuctionError::Read(ReadError::Truncated { .. }))
    ));
    let mut pending_count = huge.to_vec();
    pending_count.extend_from_slice(&[0; 12]);
    assert!(matches!(
        SmsgAuctionListPendingSales::decode_body(&pending_count),
        Err(AuctionError::Read(ReadError::Truncated { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "property helper unwraps only after successful decoder outcomes are selected"
)]
fn assert_success_properties<T, F>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, AuctionError>,
    encode: fn(&T) -> Result<Vec<u8>, AuctionError>,
    encoded_len: F,
) where
    T: std::fmt::Debug + PartialEq,
    F: Fn(&T) -> Result<usize, AuctionError>,
{
    if let Ok(decoded) = decode(input) {
        let encoded = encode(&decoded).unwrap();
        assert_eq!(encoded.len(), encoded_len(&decoded).unwrap());
        assert_eq!(encoded.len(), input.len());
        assert_eq!(decode(&encoded).unwrap(), decoded);
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "generated indices are bounded to four auctions and seven enchantment slots"
)]
fn generated_auction(seed: u32, index: usize) -> AuctionEntry {
    let index = u32::try_from(index).unwrap();
    let word = |offset: u32| {
        seed.wrapping_add(index.wrapping_mul(101))
            .wrapping_add(offset)
    };
    AuctionEntry {
        auction_id: word(0),
        item_id: word(1),
        enchantments: std::array::from_fn(|slot| {
            let slot = u32::try_from(slot).unwrap();
            let offset = slot.wrapping_mul(3);
            AuctionEnchantment {
                id: word(offset),
                duration: word(offset.wrapping_add(1)),
                charges: word(offset.wrapping_add(2)),
            }
        }),
        item_random_property_id: word(22),
        item_suffix_factor: word(23),
        item_count: word(24),
        item_charges: word(25),
        item_flags: word(26),
        owner: Guid::new((u64::from(word(27)) << 32) | u64::from(word(28))),
        start_bid: word(29),
        minimum_bid: word(30),
        buyout_amount: word(31),
        time_left_ms: word(32),
        highest_bidder: Guid::new((u64::from(word(33)) << 32) | u64::from(word(34))),
        highest_bid: word(35),
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "single arbitrary-input property exercises every auction decoder on shared samples"
)]
fn arbitrary_inputs_never_panic_across_auction_decoders() {
    proptest!(|(input in collection::vec(any::<u8>(), 0..400))| {
        drop(CmsgAuctionHello::decode_body(&input));
        drop(SmsgAuctionHello::decode_body(&input));
        drop(CmsgAuctionListItems::decode_body(&input));
        drop(CmsgAuctionListOwnerItems::decode_body(&input));
        drop(CmsgAuctionPlaceBid::decode_body(&input));
        drop(CmsgAuctionListBidderItems::decode_body(&input));
        drop(CmsgAuctionListPendingSales::decode_body(&input));
        drop(SmsgAuctionCommandResult::decode_body(&input));
        drop(SmsgAuctionListResult::decode_body(&input));
        drop(SmsgAuctionOwnerListResult::decode_body(&input));
        drop(SmsgAuctionBidderListResult::decode_body(&input));
        drop(SmsgAuctionBidderNotification::decode_body(&input));
        drop(SmsgAuctionOwnerNotification::decode_body(&input));
        drop(SmsgAuctionRemovedNotification::decode_body(&input));
        drop(SmsgAuctionListPendingSales::decode_body(&input));
        assert_success_properties(
            &input,
            CmsgAuctionHello::decode_body,
            CmsgAuctionHello::encode_body,
            CmsgAuctionHello::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionHello::decode_body,
            SmsgAuctionHello::encode_body,
            SmsgAuctionHello::encoded_body_len,
        );
        assert_success_properties(
            &input,
            CmsgAuctionListItems::decode_body,
            CmsgAuctionListItems::encode_body,
            CmsgAuctionListItems::encoded_body_len,
        );
        assert_success_properties(
            &input,
            CmsgAuctionListOwnerItems::decode_body,
            CmsgAuctionListOwnerItems::encode_body,
            CmsgAuctionListOwnerItems::encoded_body_len,
        );
        assert_success_properties(
            &input,
            CmsgAuctionPlaceBid::decode_body,
            CmsgAuctionPlaceBid::encode_body,
            CmsgAuctionPlaceBid::encoded_body_len,
        );
        assert_success_properties(
            &input,
            CmsgAuctionListBidderItems::decode_body,
            CmsgAuctionListBidderItems::encode_body,
            CmsgAuctionListBidderItems::encoded_body_len,
        );
        assert_success_properties(
            &input,
            CmsgAuctionListPendingSales::decode_body,
            CmsgAuctionListPendingSales::encode_body,
            CmsgAuctionListPendingSales::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionCommandResult::decode_body,
            SmsgAuctionCommandResult::encode_body,
            SmsgAuctionCommandResult::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionListResult::decode_body,
            SmsgAuctionListResult::encode_body,
            SmsgAuctionListResult::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionOwnerListResult::decode_body,
            SmsgAuctionOwnerListResult::encode_body,
            SmsgAuctionOwnerListResult::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionBidderListResult::decode_body,
            SmsgAuctionBidderListResult::encode_body,
            SmsgAuctionBidderListResult::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionBidderNotification::decode_body,
            SmsgAuctionBidderNotification::encode_body,
            SmsgAuctionBidderNotification::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionOwnerNotification::decode_body,
            SmsgAuctionOwnerNotification::encode_body,
            SmsgAuctionOwnerNotification::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionRemovedNotification::decode_body,
            SmsgAuctionRemovedNotification::encode_body,
            SmsgAuctionRemovedNotification::encoded_body_len,
        );
        assert_success_properties(
            &input,
            SmsgAuctionListPendingSales::decode_body,
            SmsgAuctionListPendingSales::encode_body,
            SmsgAuctionListPendingSales::encoded_body_len,
        );
    });
}

#[test]
fn generated_structured_messages_round_trip_nested_records_and_lengths() {
    proptest!(
        |(seed in any::<u32>(), auction_count in 0_usize..4, item_length in 0_usize..=255, bid_length in 0_usize..=255, sale_count in 0_usize..4, sort_count in 0_usize..=12)| {
            let auctions: Vec<AuctionEntry> = (0..auction_count)
                .map(|index| generated_auction(seed, index))
                .collect();
            let search = CmsgAuctionListItems::try_new(
                Guid::new((u64::from(seed) << 32) | u64::from(seed.rotate_left(7))),
                seed.rotate_left(3),
                vec![b'n'; usize::try_from(seed % 32).unwrap()],
                AuctionSearchFilters {
                    minimum_level: u8::try_from(seed & 0xFF).unwrap(),
                    maximum_level: u8::try_from(seed.rotate_left(1) & 0xFF).unwrap(),
                    auction_slot_id: seed.rotate_left(2),
                    auction_main_category: seed.rotate_left(5),
                    auction_sub_category: seed.rotate_left(11),
                    auction_quality: seed.rotate_left(13),
                    usable: u8::try_from(seed.rotate_left(17) & 0xFF).unwrap(),
                    is_full: u8::try_from(seed.rotate_left(23) & 0xFF).unwrap(),
                },
                (0..sort_count)
                    .map(|index| AuctionSort {
                        column: u8::try_from(index).unwrap(),
                        reversed: u8::try_from(seed.rotate_left(u32::try_from(index).unwrap()) & 0xFF).unwrap(),
                    })
                    .collect(),
            )
            .unwrap();
            let search_bytes = search.encode_body().unwrap();
            assert_success_properties(
                &search_bytes,
                CmsgAuctionListItems::decode_body,
                CmsgAuctionListItems::encode_body,
                CmsgAuctionListItems::encoded_body_len,
            );

            let list = SmsgAuctionListResult {
                auctions: auctions.clone(),
                total_amount_of_auctions: seed,
                auction_search_delay_ms: seed.rotate_right(9),
            };
            let list_bytes = list.encode_body().unwrap();
            assert_success_properties(
                &list_bytes,
                SmsgAuctionListResult::decode_body,
                SmsgAuctionListResult::encode_body,
                SmsgAuctionListResult::encoded_body_len,
            );
            let owner_list = SmsgAuctionOwnerListResult {
                auctions: auctions.clone(),
                total_amount_of_auctions: seed,
                auction_search_delay_ms: seed.rotate_right(9),
            };
            let owner_bytes = owner_list.encode_body().unwrap();
            assert_success_properties(
                &owner_bytes,
                SmsgAuctionOwnerListResult::decode_body,
                SmsgAuctionOwnerListResult::encode_body,
                SmsgAuctionOwnerListResult::encoded_body_len,
            );
            let bidder_list = SmsgAuctionBidderListResult {
                auctions,
                total_amount_of_auctions: seed,
                auction_search_delay_ms: seed.rotate_right(9),
            };
            let bidder_bytes = bidder_list.encode_body().unwrap();
            assert_success_properties(
                &bidder_bytes,
                SmsgAuctionBidderListResult::decode_body,
                SmsgAuctionBidderListResult::encode_body,
                SmsgAuctionBidderListResult::encoded_body_len,
            );

            let pending_sales = (0..sale_count)
                .map(|index| PendingAuctionSale::try_new(
                    vec![b'I'; item_length],
                    vec![b'B'; bid_length],
                    seed.wrapping_add(u32::try_from(index).unwrap()),
                    seed.rotate_left(5),
                    F32Bits::from_bits(seed.rotate_right(7)),
                ).unwrap())
                .collect();
            let pending = SmsgAuctionListPendingSales { pending_sales };
            let pending_bytes = pending.encode_body().unwrap();
            assert_success_properties(
                &pending_bytes,
                SmsgAuctionListPendingSales::decode_body,
                SmsgAuctionListPendingSales::encode_body,
                SmsgAuctionListPendingSales::encoded_body_len,
            );
        }
    );
}
