use proptest::prelude::any;

use super::super::GuildError;
use super::{
    BankToBankSwap, CmsgGuildBankBuyTab, CmsgGuildBankDepositMoney, CmsgGuildBankLogQuery,
    CmsgGuildBankMoneyWithdrawn, CmsgGuildBankQueryTab, CmsgGuildBankSwapItems,
    CmsgGuildBankTextQuery, CmsgGuildBankUpdateTab, CmsgGuildBankWithdrawMoney,
    CmsgGuildBankerActivate, CmsgSetGuildBankText, GuildBankItem, GuildBankLogEntry,
    GuildBankLogEntryData, GuildBankSlotUpdate, GuildBankSocket, GuildBankSwap, GuildBankTab,
    InventoryBankSwap, InventoryBankSwapMode, SmsgGuildBankList, SmsgGuildBankLogQuery,
    SmsgGuildBankMoneyWithdrawn, SmsgGuildBankTextQuery,
};
use crate::types::{Guid, WireCString};
use crate::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

macro_rules! fixture {
    ($name:literal) => {
        bytes_from_hex(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/spec_047/",
            $name
        )))
    };
}

macro_rules! assert_fixture_len {
    ($actual:expr, $name:literal) => {{
        let expected = fixture!($name);
        assert_eq!($actual, expected.len(), "encoded length for {}", $name);
    }};
}

macro_rules! assert_prefixes_and_trailing_rejected {
    ($decoder:path, $name:literal) => {{
        let bytes = fixture!($name);
        for prefix_length in 0..bytes.len() {
            assert!(
                $decoder(&bytes[..prefix_length]).is_err(),
                "{} accepted truncation at byte {prefix_length}",
                $name
            );
        }
        let mut suffixed = bytes;
        suffixed.push(0xA5);
        assert!(
            $decoder(&suffixed).is_err(),
            "{} accepted trailing byte",
            $name
        );
    }};
}

fn bytes_from_hex(input: &str) -> Vec<u8> {
    input
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture contains valid hex octet"))
        .collect()
}

fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).expect("test string has no interior NUL")
}

fn test_guid() -> Guid {
    Guid::new(0x0807_0605_0403_0201)
}

#[test]
fn separately_constructed_values_encode_all_independent_fixtures() {
    constructed_activation_values_match_fixtures();
    constructed_bank_list_values_match_fixtures();
    constructed_swap_values_match_fixtures();
    constructed_scalar_values_match_fixtures();
    constructed_log_values_match_fixtures();
    constructed_money_and_text_values_match_fixtures();
}

fn constructed_activation_values_match_fixtures() {
    let activation = CmsgGuildBankerActivate::new(test_guid(), true);
    assert_fixture_len!(
        activation
            .encoded_body_len()
            .expect("activation length calculation succeeds"),
        "cmsg-activate-true.hex"
    );
    assert_eq!(
        activation.encode_body().expect("activation encodes"),
        fixture!("cmsg-activate-true.hex")
    );

    let query = CmsgGuildBankQueryTab::new(test_guid(), 0x2A, false);
    assert_fixture_len!(
        query
            .encoded_body_len()
            .expect("query length calculation succeeds"),
        "cmsg-query-tab.hex"
    );
    assert_eq!(
        query.encode_body().expect("tab query encodes"),
        fixture!("cmsg-query-tab.hex")
    );
}

fn constructed_bank_list_values_match_fixtures() {
    constructed_minimal_bank_list_matches_fixture();
    constructed_tab_and_items_bank_list_matches_fixture();
    constructed_zero_random_property_list_matches_fixture();
    constructed_nonzero_tab_list_matches_fixture();
}

fn constructed_minimal_bank_list_matches_fixture() {
    let list =
        SmsgGuildBankList::try_new(0x0102_0304_0506_0708, 2, 0x1122_3344, 0, None, Vec::new())
            .expect("minimal list has no tab metadata");
    assert_fixture_len!(
        list.encoded_body_len()
            .expect("minimal list length is checked"),
        "smsg-list-minimal.hex"
    );
    assert_eq!(
        list.encode_body().expect("minimal list encodes"),
        fixture!("smsg-list-minimal.hex")
    );
}

fn constructed_tab_and_items_bank_list_matches_fixture() {
    let list = SmsgGuildBankList::try_new(
        0x0102_0304_0506_0708,
        0,
        0x1122_3344,
        1,
        Some(vec![
            GuildBankTab {
                name: wire_string(b"Items"),
                icon: wire_string(b"bag"),
            },
            GuildBankTab {
                name: wire_string(b""),
                icon: wire_string(b"x"),
            },
        ]),
        vec![
            GuildBankSlotUpdate::try_new(5, 0, None).expect("empty slot is representable"),
            GuildBankSlotUpdate::try_new(
                6,
                0x1122_3344,
                Some(
                    GuildBankItem::try_new(
                        0x5566_7788,
                        0x0102_0304,
                        Some(0xAABB_CCDD),
                        3,
                        0x1020_3040,
                        0xFE,
                        vec![
                            GuildBankSocket {
                                socket_index: 0,
                                gem_id: 0x1122_3344,
                            },
                            GuildBankSocket {
                                socket_index: 2,
                                gem_id: 0xAABB_CCDD,
                            },
                        ],
                    )
                    .expect("populated slot item fields are consistent"),
                ),
            )
            .expect("nonzero item ID selects item data"),
        ],
    )
    .expect("tab-zero full update contains tab metadata");
    assert_fixture_len!(
        list.encoded_body_len()
            .expect("nested list length is checked"),
        "smsg-list-tab-and-items.hex"
    );
    assert_eq!(
        list.encode_body().expect("nested list encodes"),
        fixture!("smsg-list-tab-and-items.hex")
    );
}

fn constructed_zero_random_property_list_matches_fixture() {
    let item = GuildBankItem::try_new(0x5566_7788, 0, None, 3, 0x1020_3040, 0xFE, Vec::new())
        .expect("zero random-property ID omits its seed");
    let list = SmsgGuildBankList::try_new(
        0x0102_0304_0506_0708,
        2,
        0x1122_3344,
        0,
        None,
        vec![
            GuildBankSlotUpdate::try_new(6, 0x1122_3344, Some(item))
                .expect("nonzero item ID selects item data"),
        ],
    )
    .expect("populated slot without a random-property seed is valid");
    assert_fixture_len!(
        list.encoded_body_len()
            .expect("zero-random-property list size is checked"),
        "smsg-list-item-random-property-zero.hex"
    );
    assert_eq!(
        list.encode_body()
            .expect("zero-random-property item encodes without seed"),
        fixture!("smsg-list-item-random-property-zero.hex")
    );
}

fn constructed_nonzero_tab_list_matches_fixture() {
    let list = SmsgGuildBankList::try_new(0x0102_0304_0506_0708, 2, 0, 7, None, Vec::new())
        .expect("nonzero tab skips metadata despite raw nonzero selector");
    assert_fixture_len!(
        list.encoded_body_len()
            .expect("unusual list length is checked"),
        "smsg-list-nonzero-tab-no-tab-records.hex"
    );
    assert_eq!(
        list.encode_body().expect("unusual selector encodes"),
        fixture!("smsg-list-nonzero-tab-no-tab-records.hex")
    );
}

fn constructed_swap_values_match_fixtures() {
    let bank_swap = CmsgGuildBankSwapItems::new(
        test_guid(),
        GuildBankSwap::Bank(BankToBankSwap {
            destination_tab: 2,
            destination_slot: 3,
            destination_item_id: 0x1122_3344,
            source_tab: 4,
            source_slot: 5,
            source_item_id: 0xA1B2_C3D4,
            unknown2: 0,
            amount: 0x0102_0304,
        }),
    );
    assert_fixture_len!(
        bank_swap
            .encoded_body_len()
            .expect("swap length calculation succeeds"),
        "cmsg-swap-bank-to-bank.hex"
    );
    assert_eq!(
        bank_swap.encode_body().expect("bank swap encodes"),
        fixture!("cmsg-swap-bank-to-bank.hex")
    );

    let bank_swap_with_raw_unknown2 = CmsgGuildBankSwapItems::new(
        test_guid(),
        GuildBankSwap::Bank(BankToBankSwap {
            destination_tab: 2,
            destination_slot: 3,
            destination_item_id: 0x1122_3344,
            source_tab: 4,
            source_slot: 5,
            source_item_id: 0xA1B2_C3D4,
            unknown2: 0xA5,
            amount: 0x0102_0304,
        }),
    );
    assert_fixture_len!(
        bank_swap_with_raw_unknown2
            .encoded_body_len()
            .expect("raw unknown2 length calculation succeeds"),
        "cmsg-swap-bank-to-bank-unknown2-raw.hex"
    );
    assert_eq!(
        bank_swap_with_raw_unknown2
            .encode_body()
            .expect("raw bank-swap unknown2 encodes"),
        fixture!("cmsg-swap-bank-to-bank-unknown2-raw.hex")
    );

    let manual_swap = CmsgGuildBankSwapItems::new(
        test_guid(),
        GuildBankSwap::Inventory(InventoryBankSwap {
            bank_tab: 6,
            bank_slot: 7,
            item_id: 0x1122_3344,
            mode: InventoryBankSwapMode::Manual {
                player_bag: 8,
                player_bag_slot: 9,
                bank_to_character_transfer: true,
                split_amount: 0x1020_3040,
            },
        }),
    );
    assert_fixture_len!(
        manual_swap
            .encoded_body_len()
            .expect("manual swap length calculation succeeds"),
        "cmsg-swap-inventory-manual.hex"
    );
    assert_eq!(
        manual_swap.encode_body().expect("manual swap encodes"),
        fixture!("cmsg-swap-inventory-manual.hex")
    );

    let automatic_swap = CmsgGuildBankSwapItems::new(
        test_guid(),
        GuildBankSwap::Inventory(InventoryBankSwap {
            bank_tab: 2,
            bank_slot: 3,
            item_id: 0,
            mode: InventoryBankSwapMode::Automatic {
                auto_count: 0x0102_0304,
                unknown3: 5,
                unknown4: 0xAABB_CCDD,
            },
        }),
    );
    assert_fixture_len!(
        automatic_swap
            .encoded_body_len()
            .expect("automatic swap length calculation succeeds"),
        "cmsg-swap-inventory-automatic.hex"
    );
    assert_eq!(
        automatic_swap
            .encode_body()
            .expect("automatic swap encodes"),
        fixture!("cmsg-swap-inventory-automatic.hex")
    );
}

fn constructed_scalar_values_match_fixtures() {
    let buy = CmsgGuildBankBuyTab::new(test_guid(), 6);
    assert_fixture_len!(
        buy.encoded_body_len()
            .expect("buy length calculation succeeds"),
        "cmsg-buy-tab.hex"
    );
    assert_eq!(
        buy.encode_body().expect("buy-tab encodes"),
        fixture!("cmsg-buy-tab.hex")
    );
    let update =
        CmsgGuildBankUpdateTab::new(test_guid(), 2, wire_string(&[0xFF]), wire_string(b"x"));
    assert_fixture_len!(
        update
            .encoded_body_len()
            .expect("tab update length is checked"),
        "cmsg-update-tab-raw-name.hex"
    );
    assert_eq!(
        update.encode_body().expect("tab update encodes"),
        fixture!("cmsg-update-tab-raw-name.hex")
    );
    let deposit = CmsgGuildBankDepositMoney::new(test_guid(), u32::MAX);
    assert_fixture_len!(
        deposit
            .encoded_body_len()
            .expect("deposit length calculation succeeds"),
        "cmsg-deposit-money-max.hex"
    );
    assert_eq!(
        deposit.encode_body().expect("deposit encodes"),
        fixture!("cmsg-deposit-money-max.hex")
    );
    let withdraw = CmsgGuildBankWithdrawMoney::new(test_guid(), 0);
    assert_fixture_len!(
        withdraw
            .encoded_body_len()
            .expect("withdrawal length calculation succeeds"),
        "cmsg-withdraw-money-zero.hex"
    );
    assert_eq!(
        withdraw.encode_body().expect("withdrawal encodes"),
        fixture!("cmsg-withdraw-money-zero.hex")
    );
}

fn constructed_log_values_match_fixtures() {
    let log_query = CmsgGuildBankLogQuery::new(5);
    assert_fixture_len!(
        log_query
            .encoded_body_len()
            .expect("log-query length calculation succeeds"),
        "msg-log-query-client.hex"
    );
    assert_eq!(
        log_query.encode_body().expect("log query encodes"),
        fixture!("msg-log-query-client.hex")
    );
    let log_response = SmsgGuildBankLogQuery::try_new(
        2,
        vec![
            GuildBankLogEntry::try_new(
                9,
                Guid::new(0x1112_1314_1516_1718),
                GuildBankLogEntryData::Money {
                    amount: 0xA1B2_C3D4,
                },
                0x0102_0304,
            )
            .expect("money event selects money data"),
            GuildBankLogEntry::try_new(
                3,
                Guid::new(0x2122_2324_2526_2728),
                GuildBankLogEntryData::Item {
                    item_id: 0x1122_3344,
                    count: 0x0506_0708,
                    other_tab: Some(7),
                },
                0x090A_0B0C,
            )
            .expect("move event includes other tab"),
            GuildBankLogEntry::try_new(
                1,
                Guid::new(0x3132_3334_3536_3738),
                GuildBankLogEntryData::Item {
                    item_id: 0x5566_7788,
                    count: 2,
                    other_tab: None,
                },
                u32::MAX,
            )
            .expect("item event omits other tab"),
            GuildBankLogEntry::try_new(
                0,
                Guid::new(0x4142_4344_4546_4748),
                GuildBankLogEntryData::Item {
                    item_id: 0x90AB_CDEF,
                    count: 0x0A0B_0C0D,
                    other_tab: None,
                },
                0x1020_3040,
            )
            .expect("unknown event uses native item fallback"),
        ],
    )
    .expect("four log records fit u8 count");
    assert_fixture_len!(
        log_response
            .encoded_body_len()
            .expect("log response length is checked"),
        "msg-log-query-server-types.hex"
    );
    assert_eq!(
        log_response.encode_body().expect("log response encodes"),
        fixture!("msg-log-query-server-types.hex")
    );
}

fn constructed_money_and_text_values_match_fixtures() {
    let empty_request = CmsgGuildBankMoneyWithdrawn::new();
    assert_fixture_len!(
        empty_request
            .encoded_body_len()
            .expect("empty request length calculation succeeds"),
        "msg-money-withdrawn-client-empty.hex"
    );
    assert_eq!(
        empty_request.encode_body().expect("empty request encodes"),
        fixture!("msg-money-withdrawn-client-empty.hex")
    );
    let money_response = SmsgGuildBankMoneyWithdrawn::new(0x1234_5678);
    assert_fixture_len!(
        money_response
            .encoded_body_len()
            .expect("money response length calculation succeeds"),
        "msg-money-withdrawn-server.hex"
    );
    assert_eq!(
        money_response
            .encode_body()
            .expect("money response encodes"),
        fixture!("msg-money-withdrawn-server.hex")
    );
    let text_query = CmsgGuildBankTextQuery::new(3);
    assert_fixture_len!(
        text_query
            .encoded_body_len()
            .expect("text-query length calculation succeeds"),
        "msg-bank-text-query-client.hex"
    );
    assert_eq!(
        text_query.encode_body().expect("text query encodes"),
        fixture!("msg-bank-text-query-client.hex")
    );
    let text_response = SmsgGuildBankTextQuery::try_new(1, wire_string(&[0x54, 0xFF, 0x78]))
        .expect("text fits the native client buffer");
    assert_fixture_len!(
        text_response
            .encoded_body_len()
            .expect("text response length is checked"),
        "msg-bank-text-query-server-raw.hex"
    );
    assert_eq!(
        text_response.encode_body().expect("text response encodes"),
        fixture!("msg-bank-text-query-server-raw.hex")
    );
    let set_text = CmsgSetGuildBankText::new(2, wire_string(b"abc"));
    assert_fixture_len!(
        set_text
            .encoded_body_len()
            .expect("set-text length is checked"),
        "cmsg-set-bank-text-raw.hex"
    );
    assert_eq!(
        set_text.encode_body().expect("set-text encodes"),
        fixture!("cmsg-set-bank-text-raw.hex")
    );
}

#[test]
fn activation_and_tab_query_match_independent_fixtures() {
    let activation_bytes = fixture!("cmsg-activate-true.hex");
    let activation = CmsgGuildBankerActivate::decode_body(&activation_bytes)
        .expect("activation fixture is a complete native body");
    assert_eq!(
        activation.banker(),
        test_guid(),
        "full GUID bytes are little-endian"
    );
    assert!(activation.full_update());
    assert_eq!(
        activation.encode_body().expect("activation encodes"),
        activation_bytes
    );

    let query_bytes = fixture!("cmsg-query-tab.hex");
    let query = CmsgGuildBankQueryTab::decode_body(&query_bytes)
        .expect("tab-query fixture is a complete native body");
    assert_eq!(query.banker(), test_guid());
    assert_eq!(query.tab(), 0x2A);
    assert!(!query.full_update());
    assert_eq!(query.encode_body().expect("query encodes"), query_bytes);
}

#[test]
fn bank_list_fixtures_cover_native_conditionals_and_item_fields() {
    let minimal_bytes = fixture!("smsg-list-minimal.hex");
    let minimal = SmsgGuildBankList::decode_body(&minimal_bytes)
        .expect("minimum list has full-update selector and slot count");
    assert_eq!(minimal.balance(), 0x0102_0304_0506_0708);
    assert_eq!(minimal.tab_id(), 2);
    assert_eq!(minimal.withdrawals_remaining(), 0x1122_3344);
    assert_eq!(minimal.full_update_selector(), 0);
    assert_eq!(minimal.tabs(), None);
    assert_eq!(minimal.slot_updates(), &[]);
    assert_eq!(minimal.encoded_body_len().expect("length is checked"), 15);
    assert_eq!(
        minimal.encode_body().expect("minimum list encodes"),
        minimal_bytes
    );

    let tabs_and_items_bytes = fixture!("smsg-list-tab-and-items.hex");
    let tabs_and_items = SmsgGuildBankList::decode_body(&tabs_and_items_bytes)
        .expect("tab-zero full update contains tabs and slot records");
    assert_eq!(tabs_and_items.full_update_selector(), 1);
    let tabs = tabs_and_items
        .tabs()
        .expect("full update at tab zero has metadata");
    assert_eq!(tabs.len(), 2);
    assert_eq!(tabs[0].name.as_bytes(), b"Items");
    assert_eq!(tabs[0].icon.as_bytes(), b"bag");
    assert_eq!(tabs[1].name.as_bytes(), b"");
    assert_eq!(tabs[1].icon.as_bytes(), b"x");
    assert_eq!(tabs_and_items.slot_updates().len(), 2);
    assert_eq!(tabs_and_items.slot_updates()[0].slot(), 5);
    assert_eq!(tabs_and_items.slot_updates()[0].item_id(), 0);
    assert!(tabs_and_items.slot_updates()[0].item().is_none());
    let item = tabs_and_items.slot_updates()[1]
        .item()
        .expect("nonzero item ID carries item data");
    assert_eq!(item.flags(), 0x5566_7788);
    assert_eq!(item.random_property_id(), 0x0102_0304);
    assert_eq!(item.random_property_seed(), Some(0xAABB_CCDD));
    assert_eq!(item.count(), 3);
    assert_eq!(item.enchant_id(), 0x1020_3040);
    assert_eq!(item.charges(), 0xFE);
    assert_eq!(item.sockets().len(), 2);
    assert_eq!(
        item.sockets()[0],
        GuildBankSocket {
            socket_index: 0,
            gem_id: 0x1122_3344,
        }
    );
    assert_eq!(
        item.sockets()[1],
        GuildBankSocket {
            socket_index: 2,
            gem_id: 0xAABB_CCDD,
        }
    );
    assert_eq!(
        tabs_and_items
            .encoded_body_len()
            .expect("length is checked"),
        71
    );
    assert_eq!(
        tabs_and_items.encode_body().expect("list encodes"),
        tabs_and_items_bytes
    );

    let zero_random_property_bytes = fixture!("smsg-list-item-random-property-zero.hex");
    let zero_random_property = SmsgGuildBankList::decode_body(&zero_random_property_bytes)
        .expect("zero random-property ID omits seed while retaining populated item");
    let item = zero_random_property.slot_updates()[0]
        .item()
        .expect("nonzero item ID selects populated item data");
    assert_eq!(item.random_property_id(), 0);
    assert_eq!(item.random_property_seed(), None);
    assert_eq!(item.flags(), 0x5566_7788);
    assert_eq!(item.count(), 3);
    assert_eq!(item.enchant_id(), 0x1020_3040);
    assert_eq!(item.charges(), 0xFE);
    assert_eq!(item.sockets(), &[]);
    assert_eq!(
        zero_random_property
            .encode_body()
            .expect("zero-random-property list re-encodes"),
        zero_random_property_bytes
    );

    let unusual_bytes = fixture!("smsg-list-nonzero-tab-no-tab-records.hex");
    let unusual = SmsgGuildBankList::decode_body(&unusual_bytes)
        .expect("nonzero tab selector does not add tab metadata");
    assert_eq!(unusual.tab_id(), 2);
    assert_eq!(unusual.full_update_selector(), 7);
    assert_eq!(unusual.tabs(), None);
    assert_eq!(unusual.slot_updates(), &[]);
    assert_eq!(
        unusual
            .encode_body()
            .expect("unusual raw selector is retained"),
        unusual_bytes
    );
}

#[test]
fn native_bank_list_get_string_capacity_and_overflow_regressions() {
    let list_bytes = fixture!("smsg-list-native-string-capacity.hex");
    let list = SmsgGuildBankList::decode_body(&list_bytes)
        .expect("maximum content plus NUL fits each native GetString buffer");
    let tab = list.tabs().expect("tab-zero full update includes metadata");
    assert_eq!(tab.len(), 1);
    assert_eq!(tab[0].name.as_bytes(), &[b'A'; 0x3F]);
    assert_eq!(tab[0].icon.as_bytes(), &[b'B'; 0xFF]);
    assert_eq!(list.slot_updates(), &[]);
    assert_eq!(list.encoded_body_len().expect("list size is checked"), 336);
    assert_eq!(
        list.encode_body().expect("capacity-boundary list encodes"),
        list_bytes
    );
    let constructed_list = SmsgGuildBankList::try_new(
        0x0102_0304_0506_0708,
        0,
        0x1122_3344,
        1,
        Some(vec![GuildBankTab {
            name: wire_string(&[b'A'; 0x3F]),
            icon: wire_string(&[b'B'; 0xFF]),
        }]),
        Vec::new(),
    )
    .expect("native-capacity strings are valid raw wire values");
    assert_eq!(
        constructed_list
            .encoded_body_len()
            .expect("size is checked"),
        336
    );
    assert_eq!(
        constructed_list
            .encode_body()
            .expect("constructed list encodes"),
        list_bytes
    );

    let missing_nul = fixture!("smsg-list-native-name-missing-nul.hex");
    assert!(matches!(
        SmsgGuildBankList::decode_body(&missing_nul),
        Err(GuildError::Read(
            crate::codec::ReadError::MissingTerminator { .. }
        ))
    ));
}

#[test]
fn native_bank_text_get_string_capacity_and_overflow_regressions() {
    let text_bytes = fixture!("msg-bank-text-native-string-capacity.hex");
    let text = SmsgGuildBankTextQuery::decode_body(&text_bytes)
        .expect("maximum content plus NUL fits native GetString buffer");
    assert_eq!(text.text().as_bytes(), &[b'T'; 0x1FFF]);
    assert_eq!(text.encoded_body_len().expect("text size is checked"), 8193);
    assert_eq!(
        text.encode_body().expect("capacity-boundary text encodes"),
        text_bytes
    );
    let constructed_text = SmsgGuildBankTextQuery::try_new(0x2A, wire_string(&[b'T'; 0x1FFF]))
        .expect("maximum native-capacity text is valid");
    assert_eq!(
        constructed_text
            .encoded_body_len()
            .expect("size is checked"),
        8193
    );
    assert_eq!(
        constructed_text
            .encode_body()
            .expect("constructed text encodes"),
        text_bytes
    );

    let missing_nul = fixture!("msg-bank-text-native-string-missing-nul.hex");
    assert!(matches!(
        SmsgGuildBankTextQuery::decode_body(&missing_nul),
        Err(GuildError::Read(
            crate::codec::ReadError::MissingTerminator { .. }
        ))
    ));
}

#[test]
fn server_to_client_constructors_reject_native_capacity_plus_one_strings() {
    assert!(
        matches!(
            SmsgGuildBankList::try_new(
                0,
                0,
                0,
                1,
                Some(vec![GuildBankTab {
                    name: wire_string(&[b'N'; 64]),
                    icon: wire_string(b""),
                }]),
                Vec::new(),
            ),
            Err(GuildError::OutOfRange {
                field: "guild-bank tab name",
                actual: 64,
                maximum: 63,
            })
        ),
        "S047-03E8-SC-TAB-NAME-CAPACITY-PLUS-ONE-CONSTRUCT"
    );

    assert!(
        matches!(
            SmsgGuildBankList::try_new(
                0,
                0,
                0,
                1,
                Some(vec![GuildBankTab {
                    name: wire_string(b""),
                    icon: wire_string(&[b'I'; 256]),
                }]),
                Vec::new(),
            ),
            Err(GuildError::OutOfRange {
                field: "guild-bank tab icon",
                actual: 256,
                maximum: 255,
            })
        ),
        "S047-03E8-SC-TAB-ICON-CAPACITY-PLUS-ONE-CONSTRUCT"
    );

    assert!(
        matches!(
            SmsgGuildBankTextQuery::try_new(0, wire_string(&[b'T'; 0x2000])),
            Err(GuildError::OutOfRange {
                field: "guild-bank tab text",
                actual: 0x2000,
                maximum: 0x1FFF,
            })
        ),
        "S047-040A-SC-TEXT-CAPACITY-PLUS-ONE-CONSTRUCT"
    );
}

#[test]
fn bank_list_constructor_preserves_empty_item_and_seed_invariants() {
    let empty =
        GuildBankSlotUpdate::try_new(5, 0, None).expect("zero item ID denotes an empty slot");
    let item = GuildBankItem::try_new(1, 0, None, 0, 0, 0, Vec::new())
        .expect("zero random-property ID omits seed");
    let occupied = GuildBankSlotUpdate::try_new(6, 9, Some(item))
        .expect("nonzero item ID carries item fields");
    let list = SmsgGuildBankList::try_new(0, 0, 0, 1, Some(Vec::new()), vec![empty, occupied])
        .expect("tab-zero full update requires tab metadata");
    assert_eq!(list.tabs(), Some(&[][..]));

    assert!(matches!(
        GuildBankSlotUpdate::try_new(
            0,
            0,
            Some(
                GuildBankItem::try_new(0, 0, None, 0, 0, 0, Vec::new())
                    .expect("valid empty item data")
            )
        ),
        Err(GuildError::ConditionalField { .. })
    ));
    assert!(matches!(
        GuildBankItem::try_new(0, 7, None, 0, 0, 0, Vec::new()),
        Err(GuildError::ConditionalField { .. })
    ));
    assert!(matches!(
        SmsgGuildBankList::try_new(0, 1, 0, 1, Some(Vec::new()), Vec::new()),
        Err(GuildError::ConditionalField { .. })
    ));
}

#[test]
fn zero_count_bank_boundaries_match_independent_fixtures() {
    let list_bytes = fixture!("smsg-list-zero-tab-slot-counts.hex");
    assert_eq!(
        list_bytes.len(),
        16,
        "S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-READ"
    );
    let decoded_list = SmsgGuildBankList::decode_body(&list_bytes)
        .expect("S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-READ: zero counts decode");
    assert_eq!(decoded_list.balance(), 0x0807_0605_0403_0201);
    assert_eq!(decoded_list.tab_id(), 0);
    assert_eq!(decoded_list.withdrawals_remaining(), 0x1122_3344);
    assert_eq!(decoded_list.full_update_selector(), 1);
    assert_eq!(decoded_list.tabs(), Some(&[][..]));
    assert_eq!(
        decoded_list.slot_updates(),
        &[],
        "S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-READ"
    );
    let constructed_list = SmsgGuildBankList::try_new(
        0x0807_0605_0403_0201,
        0,
        0x1122_3344,
        1,
        Some(Vec::new()),
        Vec::new(),
    )
    .expect("empty tab metadata and slot updates are valid");
    assert_eq!(
        constructed_list
            .encoded_body_len()
            .expect("zero-count list length is checked"),
        16,
        "S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-LENGTH"
    );
    assert_eq!(
        constructed_list
            .encode_body()
            .expect("zero-count list encodes"),
        list_bytes,
        "S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-WRITE"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-zero-tab-slot-counts.hex"
    );

    let log_bytes = fixture!("msg-log-query-server-zero-entries.hex");
    assert_eq!(log_bytes.len(), 2, "S047-03EE-SC-LOG-ZERO-ENTRIES-READ");
    let decoded_log = SmsgGuildBankLogQuery::decode_body(&log_bytes)
        .expect("S047-03EE-SC-LOG-ZERO-ENTRIES-READ: empty entry list decodes");
    assert_eq!(decoded_log.tab(), 0x2A);
    assert_eq!(
        decoded_log.entries(),
        &[],
        "S047-03EE-SC-LOG-ZERO-ENTRIES-READ"
    );
    let constructed_log =
        SmsgGuildBankLogQuery::try_new(0x2A, Vec::new()).expect("empty log response is valid");
    assert_eq!(
        constructed_log
            .encoded_body_len()
            .expect("zero-entry log length is checked"),
        2,
        "S047-03EE-SC-LOG-ZERO-ENTRIES-LENGTH"
    );
    assert_eq!(
        constructed_log
            .encode_body()
            .expect("zero-entry log response encodes"),
        log_bytes,
        "S047-03EE-SC-LOG-ZERO-ENTRIES-WRITE"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-zero-entries.hex"
    );
}

#[test]
fn all_swap_branches_match_independent_fixtures() {
    let bank_bytes = fixture!("cmsg-swap-bank-to-bank.hex");
    let bank = CmsgGuildBankSwapItems::decode_body(&bank_bytes)
        .expect("bank-to-bank fixture uses source selector one");
    assert_eq!(bank.bank(), test_guid());
    assert_eq!(
        bank.swap(),
        GuildBankSwap::Bank(BankToBankSwap {
            destination_tab: 2,
            destination_slot: 3,
            destination_item_id: 0x1122_3344,
            source_tab: 4,
            source_slot: 5,
            source_item_id: 0xA1B2_C3D4,
            unknown2: 0,
            amount: 0x0102_0304,
        })
    );
    assert_eq!(bank.encode_body().expect("bank branch encodes"), bank_bytes);

    let raw_unknown2_bytes = fixture!("cmsg-swap-bank-to-bank-unknown2-raw.hex");
    let raw_unknown2 = CmsgGuildBankSwapItems::decode_body(&raw_unknown2_bytes)
        .expect("unknown2 is retained as a raw bank-swap byte");
    assert_eq!(
        raw_unknown2.swap(),
        GuildBankSwap::Bank(BankToBankSwap {
            destination_tab: 2,
            destination_slot: 3,
            destination_item_id: 0x1122_3344,
            source_tab: 4,
            source_slot: 5,
            source_item_id: 0xA1B2_C3D4,
            unknown2: 0xA5,
            amount: 0x0102_0304,
        })
    );
    assert_eq!(
        raw_unknown2
            .encode_body()
            .expect("raw unknown2 value is preserved"),
        raw_unknown2_bytes
    );

    let manual_bytes = fixture!("cmsg-swap-inventory-manual.hex");
    let manual = CmsgGuildBankSwapItems::decode_body(&manual_bytes)
        .expect("inventory/manual fixture uses mode zero");
    assert_eq!(
        manual.swap(),
        GuildBankSwap::Inventory(InventoryBankSwap {
            bank_tab: 6,
            bank_slot: 7,
            item_id: 0x1122_3344,
            mode: InventoryBankSwapMode::Manual {
                player_bag: 8,
                player_bag_slot: 9,
                bank_to_character_transfer: true,
                split_amount: 0x1020_3040,
            },
        })
    );
    assert_eq!(
        manual.encode_body().expect("manual branch encodes"),
        manual_bytes
    );

    let automatic_bytes = fixture!("cmsg-swap-inventory-automatic.hex");
    let automatic = CmsgGuildBankSwapItems::decode_body(&automatic_bytes)
        .expect("inventory/automatic fixture uses mode one");
    assert_eq!(
        automatic.swap(),
        GuildBankSwap::Inventory(InventoryBankSwap {
            bank_tab: 2,
            bank_slot: 3,
            item_id: 0,
            mode: InventoryBankSwapMode::Automatic {
                auto_count: 0x0102_0304,
                unknown3: 5,
                unknown4: 0xAABB_CCDD,
            },
        })
    );
    assert_eq!(
        automatic.encode_body().expect("automatic branch encodes"),
        automatic_bytes
    );
}

#[test]
fn swap_rejects_unknown_branches_and_noncanonical_bool() {
    let mut unknown_source = fixture!("cmsg-swap-inventory-manual.hex");
    unknown_source[8] = 2;
    assert!(matches!(
        CmsgGuildBankSwapItems::decode_body(&unknown_source),
        Err(GuildError::InvalidSelector { value: 2, .. })
    ));

    let mut unknown_mode = fixture!("cmsg-swap-inventory-manual.hex");
    unknown_mode[15] = 2;
    assert!(matches!(
        CmsgGuildBankSwapItems::decode_body(&unknown_mode),
        Err(GuildError::InvalidSelector { value: 2, .. })
    ));

    let mut invalid_bool = fixture!("cmsg-swap-inventory-manual.hex");
    invalid_bool[18] = 2;
    assert!(matches!(
        CmsgGuildBankSwapItems::decode_body(&invalid_bool),
        Err(GuildError::InvalidBoolean { value: 2, .. })
    ));
}

#[test]
fn activation_and_query_reject_noncanonical_bool_bytes() {
    let mut activation = fixture!("cmsg-activate-true.hex");
    activation[8] = 2;
    assert!(matches!(
        CmsgGuildBankerActivate::decode_body(&activation),
        Err(GuildError::InvalidBoolean { value: 2, .. })
    ));

    let mut query = fixture!("cmsg-query-tab.hex");
    query[9] = 2;
    assert!(matches!(
        CmsgGuildBankQueryTab::decode_body(&query),
        Err(GuildError::InvalidBoolean { value: 2, .. })
    ));
}

#[test]
fn simple_tab_money_and_text_fixtures_match_exact_bytes() {
    let buy_bytes = fixture!("cmsg-buy-tab.hex");
    let buy = CmsgGuildBankBuyTab::decode_body(&buy_bytes).expect("buy-tab fixture decodes");
    assert_eq!(buy.banker(), test_guid());
    assert_eq!(buy.tab(), 6);
    assert_eq!(buy.encode_body().expect("buy-tab encodes"), buy_bytes);

    let update_bytes = fixture!("cmsg-update-tab-raw-name.hex");
    let update = CmsgGuildBankUpdateTab::decode_body(&update_bytes)
        .expect("tab-update fixture decodes raw bytes");
    assert_eq!(update.name().as_bytes(), &[0xFF]);
    assert_eq!(update.icon().as_bytes(), b"x");
    assert_eq!(
        update.encode_body().expect("tab update encodes"),
        update_bytes
    );

    let deposit_bytes = fixture!("cmsg-deposit-money-max.hex");
    let deposit = CmsgGuildBankDepositMoney::decode_body(&deposit_bytes)
        .expect("maximum deposit fixture decodes");
    assert_eq!(deposit.amount(), u32::MAX);
    assert_eq!(
        deposit.encode_body().expect("deposit encodes"),
        deposit_bytes
    );

    let withdraw_bytes = fixture!("cmsg-withdraw-money-zero.hex");
    let withdraw = CmsgGuildBankWithdrawMoney::decode_body(&withdraw_bytes)
        .expect("zero withdrawal fixture decodes");
    assert_eq!(withdraw.amount(), 0);
    assert_eq!(
        withdraw.encode_body().expect("withdrawal encodes"),
        withdraw_bytes
    );

    let log_query_bytes = fixture!("msg-log-query-client.hex");
    let log_query = CmsgGuildBankLogQuery::decode_body(&log_query_bytes)
        .expect("client log-query fixture decodes");
    assert_eq!(log_query.tab(), 5);
    assert_eq!(
        log_query.encode_body().expect("log query encodes"),
        log_query_bytes
    );

    let text_query_bytes = fixture!("msg-bank-text-query-client.hex");
    let text_query = CmsgGuildBankTextQuery::decode_body(&text_query_bytes)
        .expect("client text-query fixture decodes");
    assert_eq!(text_query.tab(), 3);
    assert_eq!(
        text_query.encode_body().expect("text query encodes"),
        text_query_bytes
    );

    let set_text_bytes = fixture!("cmsg-set-bank-text-raw.hex");
    let set_text =
        CmsgSetGuildBankText::decode_body(&set_text_bytes).expect("set-text fixture decodes");
    assert_eq!(set_text.tab(), 2);
    assert_eq!(set_text.text().as_bytes(), b"abc");
    assert_eq!(
        set_text.encode_body().expect("set text encodes"),
        set_text_bytes
    );
}

#[test]
fn log_result_fixture_covers_money_item_move_and_unknown_type() {
    let bytes = fixture!("msg-log-query-server-types.hex");
    let response = SmsgGuildBankLogQuery::decode_body(&bytes)
        .expect("log fixture has no unix-time prefix and four entries");
    assert_eq!(response.tab(), 2);
    assert_eq!(response.entries().len(), 4);
    assert_eq!(response.entries()[0].event_type(), 9);
    assert_eq!(
        response.entries()[0].player(),
        Guid::new(0x1112_1314_1516_1718)
    );
    assert_eq!(
        response.entries()[0].data(),
        GuildBankLogEntryData::Money {
            amount: 0xA1B2_C3D4
        }
    );
    assert_eq!(response.entries()[0].age(), 0x0102_0304);
    assert_eq!(
        response.entries()[1].data(),
        GuildBankLogEntryData::Item {
            item_id: 0x1122_3344,
            count: 0x0506_0708,
            other_tab: Some(7),
        }
    );
    assert_eq!(
        response.entries()[2].data(),
        GuildBankLogEntryData::Item {
            item_id: 0x5566_7788,
            count: 2,
            other_tab: None,
        }
    );
    assert_eq!(response.entries()[3].event_type(), 0);
    assert_eq!(
        response.entries()[3].data(),
        GuildBankLogEntryData::Item {
            item_id: 0x90AB_CDEF,
            count: 0x0A0B_0C0D,
            other_tab: None,
        }
    );
    assert_eq!(response.encode_body().expect("log response encodes"), bytes);

    assert!(matches!(
        GuildBankLogEntry::try_new(
            9,
            test_guid(),
            GuildBankLogEntryData::Item {
                item_id: 1,
                count: 1,
                other_tab: None,
            },
            0,
        ),
        Err(GuildError::ConditionalField { .. })
    ));
    assert!(matches!(
        GuildBankLogEntry::try_new(
            3,
            test_guid(),
            GuildBankLogEntryData::Item {
                item_id: 1,
                count: 1,
                other_tab: None,
            },
            0,
        ),
        Err(GuildError::ConditionalField { .. })
    ));
}

#[test]
fn log_result_fixtures_cover_each_native_event_selector() {
    let cases = [
        (
            "S047-03EE-SC-LOG-EVENT-4-MONEY",
            4,
            Guid::new(0x0102_0304_0506_0708),
            GuildBankLogEntryData::Money {
                amount: 0x1122_3344,
            },
            0xA1B2_C3D4,
            fixture!("msg-log-query-server-event-4.hex"),
        ),
        (
            "S047-03EE-SC-LOG-EVENT-5-MONEY",
            5,
            Guid::new(0x1112_1314_1516_1718),
            GuildBankLogEntryData::Money {
                amount: 0xA1B2_C3D4,
            },
            0x0506_0708,
            fixture!("msg-log-query-server-event-5.hex"),
        ),
        (
            "S047-03EE-SC-LOG-EVENT-6-MONEY",
            6,
            Guid::new(0x2122_2324_2526_2728),
            GuildBankLogEntryData::Money {
                amount: 0x5566_7788,
            },
            0x090A_0B0C,
            fixture!("msg-log-query-server-event-6.hex"),
        ),
        (
            "S047-03EE-SC-LOG-EVENT-7-MOVE-ITEM",
            7,
            Guid::new(0x3132_3334_3536_3738),
            GuildBankLogEntryData::Item {
                item_id: 0x1122_3344,
                count: 0x5566_7788,
                other_tab: Some(0xA5),
            },
            0x0102_0304,
            fixture!("msg-log-query-server-event-7.hex"),
        ),
        (
            "S047-03EE-SC-LOG-EVENT-8-MONEY",
            8,
            Guid::new(0x4142_4344_4546_4748),
            GuildBankLogEntryData::Money {
                amount: 0x0102_0304,
            },
            0x1020_3040,
            fixture!("msg-log-query-server-event-8.hex"),
        ),
    ];

    for (case_id, event_type, player, data, age, expected_bytes) in cases {
        let entry = GuildBankLogEntry::try_new(event_type, player, data, age)
            .expect("native event selector matches independently built tail");
        let constructed = SmsgGuildBankLogQuery::try_new(0x2A, vec![entry])
            .expect("single-entry log count fits u8");
        assert_eq!(
            constructed
                .encoded_body_len()
                .expect("log body length is checked"),
            expected_bytes.len(),
            "{case_id}-LENGTH"
        );
        assert_eq!(
            constructed.encode_body().expect("log body encodes"),
            expected_bytes,
            "{case_id}-WRITE"
        );

        let decoded = SmsgGuildBankLogQuery::decode_body(&expected_bytes)
            .expect("independent selector fixture decodes");
        let decoded_entry = decoded.entries().first().expect("fixture has one entry");
        assert_eq!(decoded_entry.event_type(), event_type, "{case_id}-READ");
        assert_eq!(decoded_entry.player(), player, "{case_id}-GUID");
        assert_eq!(decoded_entry.data(), data, "{case_id}-TAIL");
        assert_eq!(decoded_entry.age(), age, "{case_id}-AGE");
    }
}

#[test]
fn money_and_text_server_fixtures_match_exact_bytes() {
    let empty_bytes = fixture!("msg-money-withdrawn-client-empty.hex");
    let empty = CmsgGuildBankMoneyWithdrawn::decode_body(&empty_bytes)
        .expect("client request is an active empty body");
    assert_eq!(
        empty
            .encoded_body_len()
            .expect("empty-body length calculation succeeds"),
        0
    );
    assert_eq!(
        empty.encode_body().expect("empty body encodes"),
        empty_bytes
    );

    let money_bytes = fixture!("msg-money-withdrawn-server.hex");
    let money =
        SmsgGuildBankMoneyWithdrawn::decode_body(&money_bytes).expect("server response is one u32");
    assert_eq!(money.remaining(), 0x1234_5678);
    assert_eq!(
        money.encode_body().expect("money response encodes"),
        money_bytes
    );

    let text_bytes = fixture!("msg-bank-text-query-server-raw.hex");
    let text = SmsgGuildBankTextQuery::decode_body(&text_bytes)
        .expect("server text response keeps raw string bytes");
    assert_eq!(text.tab(), 1);
    assert_eq!(text.text().as_bytes(), &[0x54, 0xFF, 0x78]);
    assert_eq!(
        text.encode_body().expect("text response encodes"),
        text_bytes
    );
}

#[test]
fn all_fixture_prefixes_and_trailing_bytes_are_rejected() {
    simple_message_prefixes_are_rejected();
    list_message_prefixes_are_rejected();
    swap_and_scalar_message_prefixes_are_rejected();
    log_message_prefixes_are_rejected();
    money_and_text_message_prefixes_are_rejected();
    native_string_boundary_prefixes_are_rejected();
}

fn simple_message_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankerActivate::decode_body,
        "cmsg-activate-true.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankQueryTab::decode_body,
        "cmsg-query-tab.hex"
    );
}

fn list_message_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(SmsgGuildBankList::decode_body, "smsg-list-minimal.hex");
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-tab-and-items.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-item-random-property-zero.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-nonzero-tab-no-tab-records.hex"
    );
}

fn swap_and_scalar_message_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankSwapItems::decode_body,
        "cmsg-swap-bank-to-bank.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankSwapItems::decode_body,
        "cmsg-swap-bank-to-bank-unknown2-raw.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankSwapItems::decode_body,
        "cmsg-swap-inventory-manual.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankSwapItems::decode_body,
        "cmsg-swap-inventory-automatic.hex"
    );
    assert_prefixes_and_trailing_rejected!(CmsgGuildBankBuyTab::decode_body, "cmsg-buy-tab.hex");
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankUpdateTab::decode_body,
        "cmsg-update-tab-raw-name.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankDepositMoney::decode_body,
        "cmsg-deposit-money-max.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankWithdrawMoney::decode_body,
        "cmsg-withdraw-money-zero.hex"
    );
}

fn log_message_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankLogQuery::decode_body,
        "msg-log-query-client.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-types.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-event-4.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-event-5.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-event-6.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-event-7.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankLogQuery::decode_body,
        "msg-log-query-server-event-8.hex"
    );
}

fn money_and_text_message_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankMoneyWithdrawn::decode_body,
        "msg-money-withdrawn-client-empty.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankMoneyWithdrawn::decode_body,
        "msg-money-withdrawn-server.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgGuildBankTextQuery::decode_body,
        "msg-bank-text-query-client.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankTextQuery::decode_body,
        "msg-bank-text-query-server-raw.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        CmsgSetGuildBankText::decode_body,
        "cmsg-set-bank-text-raw.hex"
    );
}

fn native_string_boundary_prefixes_are_rejected() {
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-native-string-capacity.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankList::decode_body,
        "smsg-list-native-name-missing-nul.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankTextQuery::decode_body,
        "msg-bank-text-native-string-capacity.hex"
    );
    assert_prefixes_and_trailing_rejected!(
        SmsgGuildBankTextQuery::decode_body,
        "msg-bank-text-native-string-missing-nul.hex"
    );
}

#[test]
fn all_u8_count_maxima_decode_and_maximum_plus_one_is_rejected() {
    maximum_slot_count_round_trips();
    maximum_tab_count_round_trips();
    maximum_socket_count_round_trips();
    maximum_log_entry_count_round_trips();
    maximum_plus_one_counts_are_rejected();
}

fn maximum_slot_count_round_trips() {
    let empty_slot = GuildBankSlotUpdate::try_new(0, 0, None).expect("empty slot is valid");
    let slots = vec![empty_slot; usize::from(u8::MAX)];
    let list = SmsgGuildBankList::try_new(0, 2, 0, 0, None, slots)
        .expect("255 slot updates fit the u8 count");
    let body = list.encode_body().expect("maximum slot count encodes");
    assert_eq!(
        body.len(),
        list.encoded_body_len().expect("size is checked")
    );
    assert_eq!(
        SmsgGuildBankList::decode_body(&body)
            .expect("maximum slots decode")
            .slot_updates()
            .len(),
        255
    );
}

fn maximum_tab_count_round_trips() {
    let tabs = vec![
        GuildBankTab {
            name: wire_string(b""),
            icon: wire_string(b""),
        };
        usize::from(u8::MAX)
    ];
    let list = SmsgGuildBankList::try_new(0, 0, 0, 1, Some(tabs), Vec::new())
        .expect("255 tab records fit the u8 count");
    let body = list.encode_body().expect("maximum tab count encodes");
    assert_eq!(
        SmsgGuildBankList::decode_body(&body)
            .expect("maximum tabs decode")
            .tabs()
            .expect("tabs present")
            .len(),
        255
    );
}

fn maximum_socket_count_round_trips() {
    let sockets = vec![
        GuildBankSocket {
            socket_index: 0,
            gem_id: 0,
        };
        usize::from(u8::MAX)
    ];
    let item = GuildBankItem::try_new(0, 0, None, 0, 0, 0, sockets)
        .expect("255 socket records fit the u8 count");
    let item_slot =
        GuildBankSlotUpdate::try_new(0, 1, Some(item)).expect("nonzero item ID has data");
    let list = SmsgGuildBankList::try_new(0, 1, 0, 0, None, vec![item_slot])
        .expect("single populated slot is valid");
    let body = list.encode_body().expect("maximum socket count encodes");
    assert_eq!(
        SmsgGuildBankList::decode_body(&body)
            .expect("maximum sockets decode")
            .slot_updates()[0]
            .item()
            .expect("slot remains populated")
            .sockets()
            .len(),
        255
    );
}

fn maximum_log_entry_count_round_trips() {
    let entry = money_log_entry();
    let entries = vec![entry; usize::from(u8::MAX)];
    let response =
        SmsgGuildBankLogQuery::try_new(0, entries).expect("255 log entries fit the u8 count");
    let body = response.encode_body().expect("maximum log count encodes");
    assert_eq!(
        SmsgGuildBankLogQuery::decode_body(&body)
            .expect("maximum entries decode")
            .entries()
            .len(),
        255
    );
}

fn maximum_plus_one_counts_are_rejected() {
    let too_many_slots = vec![
        GuildBankSlotUpdate::try_new(0, 0, None).expect("empty slot is valid");
        usize::from(u8::MAX) + 1
    ];
    assert!(matches!(
        SmsgGuildBankList::try_new(0, 1, 0, 0, None, too_many_slots),
        Err(GuildError::OutOfRange { .. })
    ));
    let too_many_tabs = vec![
        GuildBankTab {
            name: wire_string(b""),
            icon: wire_string(b""),
        };
        usize::from(u8::MAX) + 1
    ];
    assert!(matches!(
        SmsgGuildBankList::try_new(0, 0, 0, 1, Some(too_many_tabs), Vec::new()),
        Err(GuildError::OutOfRange { .. })
    ));
    let too_many_sockets = vec![
        GuildBankSocket {
            socket_index: 0,
            gem_id: 0,
        };
        usize::from(u8::MAX) + 1
    ];
    assert!(matches!(
        GuildBankItem::try_new(0, 0, None, 0, 0, 0, too_many_sockets),
        Err(GuildError::OutOfRange { .. })
    ));
    let too_many_entries = vec![money_log_entry(); usize::from(u8::MAX) + 1];
    assert!(matches!(
        SmsgGuildBankLogQuery::try_new(0, too_many_entries),
        Err(GuildError::OutOfRange { .. })
    ));
}

fn money_log_entry() -> GuildBankLogEntry {
    GuildBankLogEntry::try_new(
        4,
        test_guid(),
        GuildBankLogEntryData::Money { amount: 0 },
        0,
    )
    .expect("money event uses money data")
}

#[test]
fn untrusted_counts_fail_before_missing_records_are_iterated() {
    let tabs_count_only = [
        0_u8, 0, 0, 0, 0, 0, 0, 0, // balance
        0, // tab
        0, 0, 0, 0,   // withdrawals
        1,   // full update
        255, // tab count with no string records or slot count
    ];
    assert!(SmsgGuildBankList::decode_body(&tabs_count_only).is_err());

    let slot_count_only = [
        0_u8, 0, 0, 0, 0, 0, 0, 0, // balance
        1, // tab
        0, 0, 0, 0,   // withdrawals
        0,   // full update
        255, // slot count with no records
    ];
    assert!(SmsgGuildBankList::decode_body(&slot_count_only).is_err());

    let log_count_only = [0_u8, 255];
    assert!(SmsgGuildBankLogQuery::decode_body(&log_count_only).is_err());
}

#[test]
fn all_owned_catalog_directions_resolve_to_implemented_codecs() {
    let client_opcodes: [u32; 11] = [
        CmsgGuildBankerActivate::OPCODE,
        CmsgGuildBankQueryTab::OPCODE,
        CmsgGuildBankSwapItems::OPCODE,
        CmsgGuildBankBuyTab::OPCODE,
        CmsgGuildBankUpdateTab::OPCODE,
        CmsgGuildBankDepositMoney::OPCODE,
        CmsgGuildBankWithdrawMoney::OPCODE,
        CmsgGuildBankLogQuery::OPCODE,
        CmsgGuildBankMoneyWithdrawn::OPCODE,
        CmsgGuildBankTextQuery::OPCODE,
        CmsgSetGuildBankText::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x03E6, 0x03E7, 0x03E9, 0x03EA, 0x03EB, 0x03EC, 0x03ED, 0x03EE, 0x03FE, 0x040A, 0x040B
        ]
    );
    let server_opcodes: [u16; 4] = [
        SmsgGuildBankList::OPCODE,
        SmsgGuildBankLogQuery::OPCODE,
        SmsgGuildBankMoneyWithdrawn::OPCODE,
        SmsgGuildBankTextQuery::OPCODE,
    ];
    assert_eq!(server_opcodes, [0x03E8, 0x03EE, 0x03FE, 0x040A]);

    let opcodes = [
        0x03E6_u16, 0x03E7, 0x03E8, 0x03E9, 0x03EA, 0x03EB, 0x03EC, 0x03ED, 0x03EE, 0x03FE, 0x040A,
        0x040B,
    ];
    for opcode in opcodes {
        let info = opcode_info(u32::from(opcode)).expect("SPEC-047 opcode remains catalogued");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
    }
    for opcode in [
        0x03E6_u32, 0x03E7, 0x03E9, 0x03EA, 0x03EB, 0x03EC, 0x03ED, 0x03EE, 0x03FE, 0x040A, 0x040B,
    ] {
        let info = resolve_client_opcode(ClientOpcode::new(opcode))
            .expect("native client direction resolves");
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
    }
    for opcode in [0x03E8_u16, 0x03EE, 0x03FE, 0x040A] {
        let info = resolve_server_opcode(ServerOpcode::new(opcode))
            .expect("native server direction resolves");
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
    }
    assert_eq!(
        opcode_info(u32::from(0x03EE_u16))
            .expect("shared MSG opcode is catalogued")
            .direction()
            .client_to_server(),
        DirectionClaim::Catalogued
    );
}

fn assert_successful_decode_reencodes<T: std::fmt::Debug + PartialEq>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, GuildError>,
    encode: fn(&T) -> Result<Vec<u8>, GuildError>,
) {
    if let Ok(decoded) = decode(input) {
        let encoded = encode(&decoded).expect("successfully decoded message re-encodes");
        let canonical = decode(&encoded).expect("encoded message remains wire-valid");
        assert_eq!(
            canonical, decoded,
            "canonical re-encoding preserves message"
        );
    }
}

proptest::proptest! {
    #[test]
    fn arbitrary_bytes_do_not_panic_and_successes_reencode(input in proptest::collection::vec(any::<u8>(), 0..2048)) {
        assert_successful_decode_reencodes(&input, CmsgGuildBankerActivate::decode_body, CmsgGuildBankerActivate::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankQueryTab::decode_body, CmsgGuildBankQueryTab::encode_body);
        assert_successful_decode_reencodes(&input, SmsgGuildBankList::decode_body, SmsgGuildBankList::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankSwapItems::decode_body, CmsgGuildBankSwapItems::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankBuyTab::decode_body, CmsgGuildBankBuyTab::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankUpdateTab::decode_body, CmsgGuildBankUpdateTab::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankDepositMoney::decode_body, CmsgGuildBankDepositMoney::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankWithdrawMoney::decode_body, CmsgGuildBankWithdrawMoney::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankLogQuery::decode_body, CmsgGuildBankLogQuery::encode_body);
        assert_successful_decode_reencodes(&input, SmsgGuildBankLogQuery::decode_body, SmsgGuildBankLogQuery::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankMoneyWithdrawn::decode_body, CmsgGuildBankMoneyWithdrawn::encode_body);
        assert_successful_decode_reencodes(&input, SmsgGuildBankMoneyWithdrawn::decode_body, SmsgGuildBankMoneyWithdrawn::encode_body);
        assert_successful_decode_reencodes(&input, CmsgGuildBankTextQuery::decode_body, CmsgGuildBankTextQuery::encode_body);
        assert_successful_decode_reencodes(&input, SmsgGuildBankTextQuery::decode_body, SmsgGuildBankTextQuery::encode_body);
        assert_successful_decode_reencodes(&input, CmsgSetGuildBankText::decode_body, CmsgSetGuildBankText::encode_body);
    }
}
