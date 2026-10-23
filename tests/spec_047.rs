//! Public API smoke tests for SPEC-047's independent guild-bank body fixtures.

use wrath_protocol::world::messages::guild::{
    CmsgGuildBankBuyTab, CmsgGuildBankDepositMoney, CmsgGuildBankLogQuery,
    CmsgGuildBankMoneyWithdrawn, CmsgGuildBankQueryTab, CmsgGuildBankSwapItems,
    CmsgGuildBankTextQuery, CmsgGuildBankUpdateTab, CmsgGuildBankWithdrawMoney,
    CmsgGuildBankerActivate, CmsgSetGuildBankText, GuildBankLogEntryData, GuildError,
    SmsgGuildBankList, SmsgGuildBankLogQuery, SmsgGuildBankMoneyWithdrawn, SmsgGuildBankTextQuery,
};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/spec_047/",
            $name
        ))
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture contains valid hex octets"))
        .collect::<Vec<u8>>()
    };
}

fn check_fixture<T>(
    name: &str,
    bytes: &[u8],
    expected_length: usize,
    decode: fn(&[u8]) -> Result<T, GuildError>,
    encode: fn(&T) -> Result<Vec<u8>, GuildError>,
    encoded_length: impl Fn(&T) -> Result<usize, GuildError>,
) -> Result<(), String> {
    assert_eq!(bytes.len(), expected_length, "fixture length for {name}");
    let decoded = decode(bytes).map_err(|error| format!("{name} decode failed: {error}"))?;
    let actual_length = encoded_length(&decoded)
        .map_err(|error| format!("{name} encoded length failed: {error}"))?;
    assert_eq!(actual_length, expected_length, "encoded length for {name}");
    let encoded = encode(&decoded).map_err(|error| format!("{name} encode failed: {error}"))?;
    assert_eq!(encoded.as_slice(), bytes, "public codec bytes for {name}");
    Ok(())
}

#[test]
fn client_bank_mutation_fixtures_use_public_directional_codecs() -> Result<(), String> {
    check_fixture(
        "cmsg-activate-true.hex",
        &fixture!("cmsg-activate-true.hex"),
        9,
        CmsgGuildBankerActivate::decode_body,
        CmsgGuildBankerActivate::encode_body,
        CmsgGuildBankerActivate::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-query-tab.hex",
        &fixture!("cmsg-query-tab.hex"),
        10,
        CmsgGuildBankQueryTab::decode_body,
        CmsgGuildBankQueryTab::encode_body,
        CmsgGuildBankQueryTab::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-swap-bank-to-bank.hex",
        &fixture!("cmsg-swap-bank-to-bank.hex"),
        26,
        CmsgGuildBankSwapItems::decode_body,
        CmsgGuildBankSwapItems::encode_body,
        CmsgGuildBankSwapItems::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-swap-bank-to-bank-unknown2-raw.hex",
        &fixture!("cmsg-swap-bank-to-bank-unknown2-raw.hex"),
        26,
        CmsgGuildBankSwapItems::decode_body,
        CmsgGuildBankSwapItems::encode_body,
        CmsgGuildBankSwapItems::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-swap-inventory-manual.hex",
        &fixture!("cmsg-swap-inventory-manual.hex"),
        23,
        CmsgGuildBankSwapItems::decode_body,
        CmsgGuildBankSwapItems::encode_body,
        CmsgGuildBankSwapItems::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-swap-inventory-automatic.hex",
        &fixture!("cmsg-swap-inventory-automatic.hex"),
        25,
        CmsgGuildBankSwapItems::decode_body,
        CmsgGuildBankSwapItems::encode_body,
        CmsgGuildBankSwapItems::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-buy-tab.hex",
        &fixture!("cmsg-buy-tab.hex"),
        9,
        CmsgGuildBankBuyTab::decode_body,
        CmsgGuildBankBuyTab::encode_body,
        CmsgGuildBankBuyTab::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-update-tab-raw-name.hex",
        &fixture!("cmsg-update-tab-raw-name.hex"),
        13,
        CmsgGuildBankUpdateTab::decode_body,
        CmsgGuildBankUpdateTab::encode_body,
        CmsgGuildBankUpdateTab::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-deposit-money-max.hex",
        &fixture!("cmsg-deposit-money-max.hex"),
        12,
        CmsgGuildBankDepositMoney::decode_body,
        CmsgGuildBankDepositMoney::encode_body,
        CmsgGuildBankDepositMoney::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-withdraw-money-zero.hex",
        &fixture!("cmsg-withdraw-money-zero.hex"),
        12,
        CmsgGuildBankWithdrawMoney::decode_body,
        CmsgGuildBankWithdrawMoney::encode_body,
        CmsgGuildBankWithdrawMoney::encoded_body_len,
    )?;
    Ok(())
}

#[test]
fn server_bank_list_and_log_fixtures_use_public_directional_codecs() -> Result<(), String> {
    check_fixture(
        "smsg-list-minimal.hex",
        &fixture!("smsg-list-minimal.hex"),
        15,
        SmsgGuildBankList::decode_body,
        SmsgGuildBankList::encode_body,
        SmsgGuildBankList::encoded_body_len,
    )?;
    check_fixture(
        "smsg-list-tab-and-items.hex",
        &fixture!("smsg-list-tab-and-items.hex"),
        71,
        SmsgGuildBankList::decode_body,
        SmsgGuildBankList::encode_body,
        SmsgGuildBankList::encoded_body_len,
    )?;
    check_fixture(
        "smsg-list-item-random-property-zero.hex",
        &fixture!("smsg-list-item-random-property-zero.hex"),
        38,
        SmsgGuildBankList::decode_body,
        SmsgGuildBankList::encode_body,
        SmsgGuildBankList::encoded_body_len,
    )?;
    check_fixture(
        "smsg-list-nonzero-tab-no-tab-records.hex",
        &fixture!("smsg-list-nonzero-tab-no-tab-records.hex"),
        15,
        SmsgGuildBankList::decode_body,
        SmsgGuildBankList::encode_body,
        SmsgGuildBankList::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-client.hex",
        &fixture!("msg-log-query-client.hex"),
        1,
        CmsgGuildBankLogQuery::decode_body,
        CmsgGuildBankLogQuery::encode_body,
        CmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-types.hex",
        &fixture!("msg-log-query-server-types.hex"),
        83,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-event-4.hex",
        &fixture!("msg-log-query-server-event-4.hex"),
        19,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-event-5.hex",
        &fixture!("msg-log-query-server-event-5.hex"),
        19,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-event-6.hex",
        &fixture!("msg-log-query-server-event-6.hex"),
        19,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-event-7.hex",
        &fixture!("msg-log-query-server-event-7.hex"),
        24,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-log-query-server-event-8.hex",
        &fixture!("msg-log-query-server-event-8.hex"),
        19,
        SmsgGuildBankLogQuery::decode_body,
        SmsgGuildBankLogQuery::encode_body,
        SmsgGuildBankLogQuery::encoded_body_len,
    )?;
    Ok(())
}

#[test]
fn money_and_bank_text_fixtures_cover_both_directions() -> Result<(), String> {
    check_fixture(
        "msg-money-withdrawn-client-empty.hex",
        &fixture!("msg-money-withdrawn-client-empty.hex"),
        0,
        CmsgGuildBankMoneyWithdrawn::decode_body,
        CmsgGuildBankMoneyWithdrawn::encode_body,
        CmsgGuildBankMoneyWithdrawn::encoded_body_len,
    )?;
    check_fixture(
        "msg-money-withdrawn-server.hex",
        &fixture!("msg-money-withdrawn-server.hex"),
        4,
        SmsgGuildBankMoneyWithdrawn::decode_body,
        SmsgGuildBankMoneyWithdrawn::encode_body,
        SmsgGuildBankMoneyWithdrawn::encoded_body_len,
    )?;
    check_fixture(
        "msg-bank-text-query-client.hex",
        &fixture!("msg-bank-text-query-client.hex"),
        1,
        CmsgGuildBankTextQuery::decode_body,
        CmsgGuildBankTextQuery::encode_body,
        CmsgGuildBankTextQuery::encoded_body_len,
    )?;
    check_fixture(
        "msg-bank-text-query-server-raw.hex",
        &fixture!("msg-bank-text-query-server-raw.hex"),
        5,
        SmsgGuildBankTextQuery::decode_body,
        SmsgGuildBankTextQuery::encode_body,
        SmsgGuildBankTextQuery::encoded_body_len,
    )?;
    check_fixture(
        "cmsg-set-bank-text-raw.hex",
        &fixture!("cmsg-set-bank-text-raw.hex"),
        5,
        CmsgSetGuildBankText::decode_body,
        CmsgSetGuildBankText::encode_body,
        CmsgSetGuildBankText::encoded_body_len,
    )?;
    Ok(())
}

#[test]
fn public_decoder_preserves_unknown_log_type_as_native_item_form() {
    let bytes = fixture!("msg-log-query-server-types.hex");
    let response = SmsgGuildBankLogQuery::decode_body(&bytes)
        .expect("independent log fixture uses native event tails");
    let entry = response
        .entries()
        .get(3)
        .expect("fixture includes unknown event type as final entry");
    assert_eq!(entry.event_type(), 0);
    assert_eq!(
        entry.data(),
        GuildBankLogEntryData::Item {
            item_id: 0x90AB_CDEF,
            count: 0x0A0B_0C0D,
            other_tab: None,
        }
    );
}

#[test]
fn public_bank_list_decoder_preserves_selector_and_nested_socket_values() {
    let list_bytes = fixture!("smsg-list-tab-and-items.hex");
    let list = SmsgGuildBankList::decode_body(&list_bytes)
        .expect("independent full-update fixture decodes");
    assert_eq!(list.full_update_selector(), 1);
    assert_eq!(list.tabs().expect("tab-zero update has metadata").len(), 2);
    let item = list.slot_updates()[1]
        .item()
        .expect("nonzero item ID selects item data");
    assert_eq!(item.random_property_id(), 0x0102_0304);
    assert_eq!(item.random_property_seed(), Some(0xAABB_CCDD));
    assert_eq!(item.sockets().len(), 2);
    assert_eq!(item.sockets()[1].gem_id, 0xAABB_CCDD);

    let raw_selector_bytes = fixture!("smsg-list-nonzero-tab-no-tab-records.hex");
    let raw_selector = SmsgGuildBankList::decode_body(&raw_selector_bytes)
        .expect("nonzero tab skips metadata while retaining selector");
    assert_eq!(raw_selector.full_update_selector(), 7);
    assert_eq!(raw_selector.tabs(), None);
}
