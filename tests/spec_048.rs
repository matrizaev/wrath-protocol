//! Independent public-API fixtures for SPEC-048 petition and tabard bodies.

use std::fmt::Debug;

use proptest::prelude::*;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::guild::{
    CmsgOfferPetition, CmsgPetitionBuy, CmsgPetitionQuery, CmsgPetitionShowSignatures,
    CmsgPetitionShowlist, CmsgPetitionSign, CmsgTurnInPetition, GuildError, MsgPetitionDecline,
    MsgPetitionRename, MsgTabardVendorActivate, PetitionBodyText, PetitionChoiceText,
    PetitionEmblem, PetitionRecord, PetitionShowlistEntry, PetitionSignature, PetitionTitle,
    SmsgOfferPetitionError, SmsgPetitionQueryResponse, SmsgPetitionShowSignatures,
    SmsgPetitionShowlist, SmsgPetitionSignResults, SmsgTurnInPetitionResults,
};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/spec_048/",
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
    expected: &T,
    decode: fn(&[u8]) -> Result<T, GuildError>,
    encode: fn(&T) -> Result<Vec<u8>, GuildError>,
    encoded_length: fn(&T) -> Result<usize, GuildError>,
) where
    T: Debug + PartialEq,
{
    let expected_length = encoded_length(expected);
    assert!(
        expected_length.is_ok(),
        "expected length failed for {name}: {expected_length:?}"
    );
    let Ok(expected_length) = expected_length else {
        return;
    };
    assert_eq!(
        expected_length,
        bytes.len(),
        "independent field expectation length for {name}"
    );
    let decoded = decode(bytes);
    assert!(decoded.is_ok(), "{name} fixture decode failed: {decoded:?}");
    let Ok(decoded) = decoded else {
        return;
    };
    assert_eq!(&decoded, expected, "decoded fields for {name}");
    let encoded = encode(expected);
    assert!(encoded.is_ok(), "{name} fixture encode failed: {encoded:?}");
    let Ok(encoded) = encoded else {
        return;
    };
    assert_eq!(encoded, bytes, "independent expected bytes for {name}");
    let decoded_length = encoded_length(&decoded);
    assert!(
        decoded_length.is_ok(),
        "decoded length failed for {name}: {decoded_length:?}"
    );
    let Ok(decoded_length) = decoded_length else {
        return;
    };
    assert_eq!(
        decoded_length,
        bytes.len(),
        "decoded body length for {name}"
    );
}

fn check_prefixes<T>(name: &str, bytes: &[u8], decode: fn(&[u8]) -> Result<T, GuildError>) {
    for prefix_length in 0..bytes.len() {
        let prefix = bytes.get(..prefix_length);
        assert!(
            prefix.is_some(),
            "prefix length is bounded by fixture length: {prefix_length}"
        );
        let Some(prefix) = prefix else {
            return;
        };
        assert!(
            decode(prefix).is_err(),
            "strict prefix {prefix_length} unexpectedly decoded for {name}"
        );
    }
}

fn check_suffix<T>(name: &str, bytes: &[u8], decode: fn(&[u8]) -> Result<T, GuildError>) {
    let mut extended = bytes.to_vec();
    extended.push(0);
    assert!(decode(&extended).is_err(), "suffix accepted for {name}");
}

fn check_arbitrary_codec<T>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, GuildError>,
    encode: fn(&T) -> Result<Vec<u8>, GuildError>,
    encoded_length: fn(&T) -> Result<usize, GuildError>,
) where
    T: Debug,
{
    if let Ok(decoded) = decode(bytes) {
        let decoded_length = encoded_length(&decoded);
        assert!(
            decoded_length.is_ok(),
            "accepted body length failed: {decoded_length:?}"
        );
        let Ok(decoded_length) = decoded_length else {
            return;
        };
        assert_eq!(
            decoded_length,
            bytes.len(),
            "successful complete decode consumes entire input"
        );
        let encoded = encode(&decoded);
        assert!(
            encoded.is_ok(),
            "accepted value re-encode failed: {encoded:?}"
        );
        let Ok(encoded) = encoded else {
            return;
        };
        assert_eq!(encoded, bytes, "successful decode preserves all wire bytes");
    }
}

fn guid(value: u64) -> Guid {
    Guid::new(value)
}

#[test]
fn opcode_constant_widths_follow_message_direction() {
    let client_opcodes: [u32; 7] = [
        CmsgPetitionShowlist::OPCODE,
        CmsgPetitionBuy::OPCODE,
        CmsgPetitionShowSignatures::OPCODE,
        CmsgPetitionSign::OPCODE,
        CmsgOfferPetition::OPCODE,
        CmsgTurnInPetition::OPCODE,
        CmsgPetitionQuery::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [0x01BB, 0x01BD, 0x01BE, 0x01C0, 0x01C3, 0x01C4, 0x01C6]
    );

    let server_opcodes: [u16; 5] = [
        SmsgPetitionShowlist::OPCODE,
        SmsgPetitionShowSignatures::OPCODE,
        SmsgPetitionSignResults::OPCODE,
        SmsgTurnInPetitionResults::OPCODE,
        SmsgOfferPetitionError::OPCODE,
    ];
    assert_eq!(server_opcodes, [0x01BC, 0x01BF, 0x01C1, 0x01C5, 0x038F]);

    let shared_client_opcodes: [u32; 3] = [
        MsgPetitionDecline::CLIENT_OPCODE,
        MsgTabardVendorActivate::CLIENT_OPCODE,
        MsgPetitionRename::CLIENT_OPCODE,
    ];
    let shared_server_opcodes: [u16; 3] = [
        MsgPetitionDecline::SERVER_OPCODE,
        MsgTabardVendorActivate::SERVER_OPCODE,
        MsgPetitionRename::SERVER_OPCODE,
    ];
    assert_eq!(shared_client_opcodes, [0x01C2, 0x01F2, 0x02C1]);
    assert_eq!(shared_server_opcodes, [0x01C2, 0x01F2, 0x02C1]);
}

fn raw_string(value: &[u8]) -> WireCString {
    let result = WireCString::try_from_bytes(value);
    assert!(
        result.is_ok(),
        "fixture string excludes interior NUL: {result:?}"
    );
    let Ok(value) = result else {
        return WireCString::default();
    };
    value
}

fn petition_title(bytes: &[u8]) -> PetitionTitle {
    let result = PetitionTitle::try_from_bytes(bytes);
    assert!(
        result.is_ok(),
        "fixture title fits native capacity: {result:?}"
    );
    let Ok(value) = result else {
        return PetitionTitle::default();
    };
    value
}

fn petition_body_text(bytes: &[u8]) -> PetitionBodyText {
    let result = PetitionBodyText::try_from_bytes(bytes);
    assert!(
        result.is_ok(),
        "fixture body fits native capacity: {result:?}"
    );
    let Ok(value) = result else {
        return PetitionBodyText::default();
    };
    value
}

fn petition_choice_text(bytes: &[u8]) -> PetitionChoiceText {
    let result = PetitionChoiceText::try_from_bytes(bytes);
    assert!(
        result.is_ok(),
        "fixture choice fits native capacity: {result:?}"
    );
    let Ok(value) = result else {
        return PetitionChoiceText::default();
    };
    value
}

fn repeated_title(byte: u8, length: usize) -> PetitionTitle {
    petition_title(&vec![byte; length])
}

fn repeated_body_text(byte: u8, length: usize) -> PetitionBodyText {
    petition_body_text(&vec![byte; length])
}

fn repeated_choice_text(byte: u8, length: usize) -> PetitionChoiceText {
    petition_choice_text(&vec![byte; length])
}

fn empty_petition_record() -> PetitionRecord {
    PetitionRecord {
        id: 0,
        owner: guid(0),
        title: PetitionTitle::default(),
        body_text: PetitionBodyText::default(),
        minimum_signatures: 0,
        maximum_signatures: 0,
        deadline: 0,
        issue_date: 0,
        allowed_guild_id: 0,
        allowed_classes: 0,
        allowed_races: 0,
        allowed_genders: 0,
        allowed_min_level: 0,
        allowed_max_level: 0,
        num_choices: 0,
        choice_texts: std::array::from_fn(|_| PetitionChoiceText::default()),
        muid: 0,
        charter_type: 0,
    }
}

fn petition_record() -> PetitionRecord {
    PetitionRecord {
        id: 0x1122_3344,
        owner: guid(0x8877_6655_4433_2211),
        title: petition_title(b"Guild"),
        body_text: petition_body_text(b"Charter"),
        minimum_signatures: 0x0102_0304,
        maximum_signatures: 0x1112_1314,
        deadline: 0x2122_2324,
        issue_date: 0x3132_3334,
        allowed_guild_id: 0x4142_4344,
        allowed_classes: 0x5152_5354,
        allowed_races: 0x6162_6364,
        allowed_genders: 0x7172,
        allowed_min_level: 0x8182_8384,
        allowed_max_level: 0x9192_9394,
        num_choices: 0xA1A2_A3A4,
        choice_texts: [
            petition_choice_text(b"first"),
            petition_choice_text(b""),
            petition_choice_text(b"third"),
            petition_choice_text(b""),
            petition_choice_text(b""),
            petition_choice_text(b""),
            petition_choice_text(b""),
            petition_choice_text(b""),
            petition_choice_text(b""),
            petition_choice_text(b""),
        ],
        muid: 0xB1B2_B3B4,
        charter_type: 0xC1C2_C3C4,
    }
}

#[test]
fn client_petition_request_fixtures_match_independent_bytes() {
    let showlist = CmsgPetitionShowlist {
        npc: guid(0x0102_0304_0506_0708),
    };
    check_fixture(
        "01BB CMSG_PETITION_SHOWLIST",
        &fixture!("cmsg-showlist.hex"),
        &showlist,
        CmsgPetitionShowlist::decode_body,
        CmsgPetitionShowlist::encode_body,
        CmsgPetitionShowlist::encoded_body_len,
    );

    let buy = CmsgPetitionBuy {
        npc: guid(0x0102_0304_0506_0708),
        petition: petition_record(),
    };
    check_fixture(
        "01BD CMSG_PETITION_BUY",
        &fixture!("cmsg-petition-buy.hex"),
        &buy,
        CmsgPetitionBuy::decode_body,
        CmsgPetitionBuy::encode_body,
        CmsgPetitionBuy::encoded_body_len,
    );
    let empty_buy = CmsgPetitionBuy {
        npc: guid(0),
        petition: empty_petition_record(),
    };
    check_fixture(
        "01BD CMSG_PETITION_BUY empty strings",
        &fixture!("cmsg-petition-buy-empty-record.hex"),
        &empty_buy,
        CmsgPetitionBuy::decode_body,
        CmsgPetitionBuy::encode_body,
        CmsgPetitionBuy::encoded_body_len,
    );

    let show_signatures = CmsgPetitionShowSignatures {
        item: guid(0x1020_3040_5060_7080),
    };
    check_fixture(
        "01BE CMSG_PETITION_SHOW_SIGNATURES",
        &fixture!("cmsg-show-signatures.hex"),
        &show_signatures,
        CmsgPetitionShowSignatures::decode_body,
        CmsgPetitionShowSignatures::encode_body,
        CmsgPetitionShowSignatures::encoded_body_len,
    );

    let sign = CmsgPetitionSign {
        petition: guid(0x0102_0304_0506_0708),
        slot: 0x7F,
    };
    check_fixture(
        "01C0 CMSG_PETITION_SIGN",
        &fixture!("cmsg-petition-sign.hex"),
        &sign,
        CmsgPetitionSign::decode_body,
        CmsgPetitionSign::encode_body,
        CmsgPetitionSign::encoded_body_len,
    );

    let offer = CmsgOfferPetition {
        unknown: 0xA1B2_C3D4,
        petition: guid(0x0102_0304_0506_0708),
        target: guid(0x1112_1314_1516_1718),
    };
    check_fixture(
        "01C3 CMSG_OFFER_PETITION",
        &fixture!("cmsg-offer-petition.hex"),
        &offer,
        CmsgOfferPetition::decode_body,
        CmsgOfferPetition::encode_body,
        CmsgOfferPetition::encoded_body_len,
    );

    let query = CmsgPetitionQuery {
        petition_id: 0x1234_5678,
        petition: guid(0x8877_6655_4433_2211),
    };
    check_fixture(
        "01C6 CMSG_PETITION_QUERY",
        &fixture!("cmsg-petition-query.hex"),
        &query,
        CmsgPetitionQuery::decode_body,
        CmsgPetitionQuery::encode_body,
        CmsgPetitionQuery::encoded_body_len,
    );
}

#[test]
fn server_petition_list_and_signature_fixtures_match_independent_bytes() {
    let empty_showlist = SmsgPetitionShowlist::try_new(guid(0x0807_0605_0403_0201), Vec::new())
        .expect("empty petition list count fits u8");
    check_fixture(
        "01BC SMSG_PETITION_SHOWLIST empty",
        &fixture!("smsg-showlist-empty.hex"),
        &empty_showlist,
        SmsgPetitionShowlist::decode_body,
        SmsgPetitionShowlist::encode_body,
        SmsgPetitionShowlist::encoded_body_len,
    );

    let two_entry_showlist = SmsgPetitionShowlist::try_new(
        guid(0x0807_0605_0403_0201),
        vec![
            PetitionShowlistEntry {
                index: 0x1111_1111,
                charter_entry: 0x2222_2222,
                display_id: 0x3333_3333,
                cost: 0x4444_4444,
                charter_type: 0x5555_5555,
                required_signatures: 0x6666_6666,
            },
            PetitionShowlistEntry {
                index: 0x7777_7777,
                charter_entry: 0x8888_8888,
                display_id: 0x9999_9999,
                cost: 0xAAAA_AAAA,
                charter_type: 0xBBBB_BBBB,
                required_signatures: 0xCCCC_CCCC,
            },
        ],
    )
    .expect("two petition entries fit u8 count");
    check_fixture(
        "01BC SMSG_PETITION_SHOWLIST two entries",
        &fixture!("smsg-showlist-two.hex"),
        &two_entry_showlist,
        SmsgPetitionShowlist::decode_body,
        SmsgPetitionShowlist::encode_body,
        SmsgPetitionShowlist::encoded_body_len,
    );

    let empty_signatures = SmsgPetitionShowSignatures::try_new(
        guid(0x0102_0304_0506_0708),
        guid(0x1112_1314_1516_1718),
        0x2122_2324,
        Vec::new(),
    )
    .expect("empty signature count fits u8");
    check_fixture(
        "01BF SMSG_PETITION_SHOW_SIGNATURES empty",
        &fixture!("smsg-signatures-empty.hex"),
        &empty_signatures,
        SmsgPetitionShowSignatures::decode_body,
        SmsgPetitionShowSignatures::encode_body,
        SmsgPetitionShowSignatures::encoded_body_len,
    );

    let two_signatures = SmsgPetitionShowSignatures::try_new(
        guid(0x0102_0304_0506_0708),
        guid(0x1112_1314_1516_1718),
        0x2122_2324,
        vec![
            PetitionSignature {
                signer: guid(0x3132_3334_3536_3738),
                unknown: 0x4142_4344,
            },
            PetitionSignature {
                signer: guid(0x5152_5354_5556_5758),
                unknown: 0x6162_6364,
            },
        ],
    )
    .expect("two signature records fit u8 count");
    check_fixture(
        "01BF SMSG_PETITION_SHOW_SIGNATURES two signers",
        &fixture!("smsg-signatures-two.hex"),
        &two_signatures,
        SmsgPetitionShowSignatures::decode_body,
        SmsgPetitionShowSignatures::encode_body,
        SmsgPetitionShowSignatures::encoded_body_len,
    );
}

#[test]
fn petition_results_and_bidirectional_forms_match_independent_bytes() {
    let sign_result = SmsgPetitionSignResults {
        petition: guid(0x0102_0304_0506_0708),
        signer: guid(0x1112_1314_1516_1718),
        result: 0xDEAD_BEEF,
    };
    check_fixture(
        "01C1 SMSG_PETITION_SIGN_RESULTS unknown result",
        &fixture!("smsg-sign-results.hex"),
        &sign_result,
        SmsgPetitionSignResults::decode_body,
        SmsgPetitionSignResults::encode_body,
        SmsgPetitionSignResults::encoded_body_len,
    );

    let decline = MsgPetitionDecline {
        guid: guid(0x8877_6655_4433_2211),
    };
    let decline_bytes = fixture!("msg-petition-decline.hex");
    check_fixture(
        "01C2 MSG_PETITION_DECLINE C-to-S",
        &decline_bytes,
        &decline,
        MsgPetitionDecline::decode_body,
        MsgPetitionDecline::encode_body,
        MsgPetitionDecline::encoded_body_len,
    );
    check_fixture(
        "01C2 MSG_PETITION_DECLINE S-to-C",
        &decline_bytes,
        &decline,
        MsgPetitionDecline::decode_body,
        MsgPetitionDecline::encode_body,
        MsgPetitionDecline::encoded_body_len,
    );

    let tabard = MsgTabardVendorActivate {
        vendor: guid(0x0102_0304_0506_0708),
    };
    let tabard_bytes = fixture!("msg-tabard-activate.hex");
    check_fixture(
        "01F2 MSG_TABARDVENDOR_ACTIVATE C-to-S",
        &tabard_bytes,
        &tabard,
        MsgTabardVendorActivate::decode_body,
        MsgTabardVendorActivate::encode_body,
        MsgTabardVendorActivate::encoded_body_len,
    );
    check_fixture(
        "01F2 MSG_TABARDVENDOR_ACTIVATE S-to-C",
        &tabard_bytes,
        &tabard,
        MsgTabardVendorActivate::decode_body,
        MsgTabardVendorActivate::encode_body,
        MsgTabardVendorActivate::encoded_body_len,
    );

    let rename = MsgPetitionRename {
        petition: guid(0x0102_0304_0506_0708),
        new_name: raw_string(b"New \xffGuild"),
    };
    let rename_bytes = fixture!("msg-petition-rename.hex");
    check_fixture(
        "02C1 MSG_PETITION_RENAME C-to-S",
        &rename_bytes,
        &rename,
        MsgPetitionRename::decode_body,
        MsgPetitionRename::encode_body,
        MsgPetitionRename::encoded_body_len,
    );
    check_fixture(
        "02C1 MSG_PETITION_RENAME S-to-C",
        &rename_bytes,
        &rename,
        MsgPetitionRename::decode_body,
        MsgPetitionRename::encode_body,
        MsgPetitionRename::encoded_body_len,
    );
}

#[test]
fn petition_turn_in_and_query_response_fixtures_match_independent_bytes() {
    let guild_turn_in = CmsgTurnInPetition {
        petition: guid(0x0102_0304_0506_0708),
        emblem: None,
    };
    check_fixture(
        "01C4 CMSG_TURN_IN_PETITION GUID-only",
        &fixture!("cmsg-turn-in-guild.hex"),
        &guild_turn_in,
        CmsgTurnInPetition::decode_body,
        CmsgTurnInPetition::encode_body,
        CmsgTurnInPetition::encoded_body_len,
    );

    let emblem_turn_in = CmsgTurnInPetition {
        petition: guid(0x0102_0304_0506_0708),
        emblem: Some(PetitionEmblem {
            background_color: 0x1122_3344,
            emblem_style: 0x2233_4455,
            emblem_color: 0x3344_5566,
            border_style: 0x4455_6677,
            border_color: 0x5566_7788,
        }),
    };
    check_fixture(
        "01C4 CMSG_TURN_IN_PETITION five-word tail",
        &fixture!("cmsg-turn-in-emblem.hex"),
        &emblem_turn_in,
        CmsgTurnInPetition::decode_body,
        CmsgTurnInPetition::encode_body,
        CmsgTurnInPetition::encoded_body_len,
    );
    let sentinel = fixture!("cmsg-turn-in-sentinel.hex");
    check_fixture(
        "01C4 CMSG_TURN_IN_PETITION all-ones sentinel tail",
        &sentinel,
        &CmsgTurnInPetition {
            petition: guid(0x0102_0304_0506_0708),
            emblem: Some(PetitionEmblem {
                background_color: u32::MAX,
                emblem_style: u32::MAX,
                emblem_color: u32::MAX,
                border_style: u32::MAX,
                border_color: u32::MAX,
            }),
        },
        CmsgTurnInPetition::decode_body,
        CmsgTurnInPetition::encode_body,
        CmsgTurnInPetition::encoded_body_len,
    );

    let turn_in_result = SmsgTurnInPetitionResults {
        result: 0x89AB_CDEF,
    };
    check_fixture(
        "01C5 SMSG_TURN_IN_PETITION_RESULTS unknown result",
        &fixture!("smsg-turn-in-results.hex"),
        &turn_in_result,
        SmsgTurnInPetitionResults::decode_body,
        SmsgTurnInPetitionResults::encode_body,
        SmsgTurnInPetitionResults::encoded_body_len,
    );

    let query_response = SmsgPetitionQueryResponse {
        petition: petition_record(),
    };
    check_fixture(
        "01C7 SMSG_PETITION_QUERY_RESPONSE ten independent choice C strings",
        &fixture!("smsg-petition-query-response.hex"),
        &query_response,
        SmsgPetitionQueryResponse::decode_body,
        SmsgPetitionQueryResponse::encode_body,
        SmsgPetitionQueryResponse::encoded_body_len,
    );
    let empty_query_response = SmsgPetitionQueryResponse {
        petition: empty_petition_record(),
    };
    check_fixture(
        "01C7 SMSG_PETITION_QUERY_RESPONSE empty strings",
        &fixture!("smsg-petition-query-response-empty-record.hex"),
        &empty_query_response,
        SmsgPetitionQueryResponse::decode_body,
        SmsgPetitionQueryResponse::encode_body,
        SmsgPetitionQueryResponse::encoded_body_len,
    );

    let offer_error = SmsgOfferPetitionError {
        target: guid(0x7766_5544_3322_1100),
    };
    check_fixture(
        "038F SMSG_OFFER_PETITION_ERROR registered GUID body",
        &fixture!("smsg-offer-petition-error.hex"),
        &offer_error,
        SmsgOfferPetitionError::decode_body,
        SmsgOfferPetitionError::encode_body,
        SmsgOfferPetitionError::encoded_body_len,
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "single fixture matrix verifies strict boundaries for every petition body layout"
)]
fn every_fixed_and_counted_fixture_rejects_strict_prefixes_and_suffixes() {
    let showlist_request = fixture!("cmsg-showlist.hex");
    check_prefixes(
        "CMSG_PETITION_SHOWLIST",
        &showlist_request,
        CmsgPetitionShowlist::decode_body,
    );
    let showlist_empty = fixture!("smsg-showlist-empty.hex");
    check_prefixes(
        "empty SMSG_PETITION_SHOWLIST",
        &showlist_empty,
        SmsgPetitionShowlist::decode_body,
    );
    let showlist_two = fixture!("smsg-showlist-two.hex");
    check_prefixes(
        "two-entry SMSG_PETITION_SHOWLIST",
        &showlist_two,
        SmsgPetitionShowlist::decode_body,
    );
    let showlist_maximum = fixture!("smsg-showlist-maximum-10.hex");
    check_prefixes(
        "maximum ten-entry SMSG_PETITION_SHOWLIST",
        &showlist_maximum,
        SmsgPetitionShowlist::decode_body,
    );
    let buy = fixture!("cmsg-petition-buy.hex");
    check_prefixes("CMSG_PETITION_BUY", &buy, CmsgPetitionBuy::decode_body);
    let empty_buy = fixture!("cmsg-petition-buy-empty-record.hex");
    check_prefixes(
        "empty-string CMSG_PETITION_BUY",
        &empty_buy,
        CmsgPetitionBuy::decode_body,
    );
    let show_signatures = fixture!("cmsg-show-signatures.hex");
    check_prefixes(
        "CMSG_PETITION_SHOW_SIGNATURES",
        &show_signatures,
        CmsgPetitionShowSignatures::decode_body,
    );
    let signatures_empty = fixture!("smsg-signatures-empty.hex");
    check_prefixes(
        "empty SMSG_PETITION_SHOW_SIGNATURES",
        &signatures_empty,
        SmsgPetitionShowSignatures::decode_body,
    );
    let signatures_two = fixture!("smsg-signatures-two.hex");
    check_prefixes(
        "two-signature SMSG_PETITION_SHOW_SIGNATURES",
        &signatures_two,
        SmsgPetitionShowSignatures::decode_body,
    );
    let sign = fixture!("cmsg-petition-sign.hex");
    check_prefixes("CMSG_PETITION_SIGN", &sign, CmsgPetitionSign::decode_body);
    let sign_results = fixture!("smsg-sign-results.hex");
    check_prefixes(
        "SMSG_PETITION_SIGN_RESULTS",
        &sign_results,
        SmsgPetitionSignResults::decode_body,
    );
    let decline = fixture!("msg-petition-decline.hex");
    check_prefixes(
        "MSG_PETITION_DECLINE",
        &decline,
        MsgPetitionDecline::decode_body,
    );
    let offer = fixture!("cmsg-offer-petition.hex");
    check_prefixes(
        "CMSG_OFFER_PETITION",
        &offer,
        CmsgOfferPetition::decode_body,
    );
    let turn_in_guild = fixture!("cmsg-turn-in-guild.hex");
    check_prefixes(
        "GUID-only CMSG_TURN_IN_PETITION",
        &turn_in_guild,
        CmsgTurnInPetition::decode_body,
    );
    let turn_in_emblem = fixture!("cmsg-turn-in-emblem.hex");
    for prefix_length in 0..turn_in_emblem.len() {
        if prefix_length == 8 {
            let prefix = turn_in_emblem
                .get(..prefix_length)
                .expect("8-byte prefix exists");
            let decoded = CmsgTurnInPetition::decode_body(prefix)
                .expect("8-byte turn-in prefix is independently valid GUID-only form");
            assert_eq!(decoded.emblem, None);
        } else {
            let prefix = turn_in_emblem
                .get(..prefix_length)
                .expect("prefix length is bounded by fixture length");
            assert!(
                CmsgTurnInPetition::decode_body(prefix).is_err(),
                "unexpected turn-in prefix success at {prefix_length}"
            );
        }
    }
    let sentinel = fixture!("cmsg-turn-in-sentinel.hex");
    for prefix_length in 0..sentinel.len() {
        let prefix = sentinel
            .get(..prefix_length)
            .expect("prefix length is bounded by sentinel fixture length");
        if prefix_length == 8 {
            let decoded = CmsgTurnInPetition::decode_body(prefix)
                .expect("8-byte sentinel prefix is valid GUID-only form");
            assert_eq!(decoded.emblem, None);
        } else {
            assert!(
                CmsgTurnInPetition::decode_body(prefix).is_err(),
                "unexpected sentinel turn-in prefix success at {prefix_length}"
            );
        }
    }
    let turn_in_results = fixture!("smsg-turn-in-results.hex");
    check_prefixes(
        "SMSG_TURN_IN_PETITION_RESULTS",
        &turn_in_results,
        SmsgTurnInPetitionResults::decode_body,
    );
    let query = fixture!("cmsg-petition-query.hex");
    check_prefixes(
        "CMSG_PETITION_QUERY",
        &query,
        CmsgPetitionQuery::decode_body,
    );
    let query_response = fixture!("smsg-petition-query-response.hex");
    check_prefixes(
        "SMSG_PETITION_QUERY_RESPONSE",
        &query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    let empty_query_response = fixture!("smsg-petition-query-response-empty-record.hex");
    check_prefixes(
        "empty-string SMSG_PETITION_QUERY_RESPONSE",
        &empty_query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    let maximum_query_response = fixture!("smsg-petition-query-response-max-strings.hex");
    check_prefixes(
        "maximum-capacity SMSG_PETITION_QUERY_RESPONSE",
        &maximum_query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    let tabard = fixture!("msg-tabard-activate.hex");
    check_prefixes(
        "MSG_TABARDVENDOR_ACTIVATE",
        &tabard,
        MsgTabardVendorActivate::decode_body,
    );
    let rename = fixture!("msg-petition-rename.hex");
    check_prefixes(
        "MSG_PETITION_RENAME",
        &rename,
        MsgPetitionRename::decode_body,
    );
    let offer_error = fixture!("smsg-offer-petition-error.hex");
    check_prefixes(
        "SMSG_OFFER_PETITION_ERROR",
        &offer_error,
        SmsgOfferPetitionError::decode_body,
    );

    check_suffix(
        "CMSG_PETITION_SHOWLIST",
        &showlist_request,
        CmsgPetitionShowlist::decode_body,
    );
    check_suffix(
        "empty SMSG_PETITION_SHOWLIST",
        &showlist_empty,
        SmsgPetitionShowlist::decode_body,
    );
    check_suffix(
        "SMSG_PETITION_SHOWLIST",
        &showlist_two,
        SmsgPetitionShowlist::decode_body,
    );
    check_suffix(
        "maximum ten-entry SMSG_PETITION_SHOWLIST",
        &showlist_maximum,
        SmsgPetitionShowlist::decode_body,
    );
    check_suffix("CMSG_PETITION_BUY", &buy, CmsgPetitionBuy::decode_body);
    check_suffix(
        "empty-string CMSG_PETITION_BUY",
        &empty_buy,
        CmsgPetitionBuy::decode_body,
    );
    check_suffix(
        "CMSG_PETITION_SHOW_SIGNATURES",
        &show_signatures,
        CmsgPetitionShowSignatures::decode_body,
    );
    check_suffix(
        "empty SMSG_PETITION_SHOW_SIGNATURES",
        &signatures_empty,
        SmsgPetitionShowSignatures::decode_body,
    );
    check_suffix(
        "SMSG_PETITION_SHOW_SIGNATURES",
        &signatures_two,
        SmsgPetitionShowSignatures::decode_body,
    );
    check_suffix("CMSG_PETITION_SIGN", &sign, CmsgPetitionSign::decode_body);
    check_suffix(
        "SMSG_PETITION_SIGN_RESULTS",
        &sign_results,
        SmsgPetitionSignResults::decode_body,
    );
    check_suffix(
        "MSG_PETITION_DECLINE",
        &decline,
        MsgPetitionDecline::decode_body,
    );
    check_suffix(
        "CMSG_OFFER_PETITION",
        &offer,
        CmsgOfferPetition::decode_body,
    );
    check_suffix(
        "CMSG_TURN_IN_PETITION GUID-only",
        &turn_in_guild,
        CmsgTurnInPetition::decode_body,
    );
    check_suffix(
        "CMSG_TURN_IN_PETITION with emblem",
        &turn_in_emblem,
        CmsgTurnInPetition::decode_body,
    );
    check_suffix(
        "CMSG_TURN_IN_PETITION sentinel tail",
        &sentinel,
        CmsgTurnInPetition::decode_body,
    );
    check_suffix(
        "SMSG_TURN_IN_PETITION_RESULTS",
        &turn_in_results,
        SmsgTurnInPetitionResults::decode_body,
    );
    check_suffix(
        "CMSG_PETITION_QUERY",
        &query,
        CmsgPetitionQuery::decode_body,
    );
    check_suffix(
        "SMSG_PETITION_QUERY_RESPONSE",
        &query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    check_suffix(
        "empty-string SMSG_PETITION_QUERY_RESPONSE",
        &empty_query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    check_suffix(
        "maximum-capacity SMSG_PETITION_QUERY_RESPONSE",
        &maximum_query_response,
        SmsgPetitionQueryResponse::decode_body,
    );
    check_suffix(
        "MSG_TABARDVENDOR_ACTIVATE",
        &tabard,
        MsgTabardVendorActivate::decode_body,
    );
    check_suffix(
        "MSG_PETITION_RENAME",
        &rename,
        MsgPetitionRename::decode_body,
    );
    check_suffix(
        "SMSG_OFFER_PETITION_ERROR",
        &offer_error,
        SmsgOfferPetitionError::decode_body,
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "boundary case compares native capacities, exact maximum body bytes, and over-limit rejection"
)]
fn petition_strings_obey_native_buffer_capacities() {
    let mut record = petition_record();
    record.title = repeated_title(b'A', 255);
    record.body_text = repeated_body_text(b'B', 4_095);
    record.choice_texts = [
        repeated_choice_text(b'C', 63),
        repeated_choice_text(b'D', 63),
        repeated_choice_text(b'E', 63),
        repeated_choice_text(b'F', 63),
        repeated_choice_text(b'G', 63),
        repeated_choice_text(b'H', 63),
        repeated_choice_text(b'I', 63),
        repeated_choice_text(b'J', 63),
        repeated_choice_text(b'K', 63),
        repeated_choice_text(b'L', 63),
    ];
    let response = SmsgPetitionQueryResponse { petition: record };
    let valid = fixture!("smsg-petition-query-response-max-strings.hex");
    check_fixture(
        "SMSG_PETITION_QUERY_RESPONSE maximum native C-string capacities",
        &valid,
        &response,
        SmsgPetitionQueryResponse::decode_body,
        SmsgPetitionQueryResponse::encode_body,
        SmsgPetitionQueryResponse::encoded_body_len,
    );
    assert_eq!(valid.len(), 5_054);
    let maximum_buy = CmsgPetitionBuy {
        npc: guid(0x0102_0304_0506_0708),
        petition: response.petition,
    };
    let mut expected_buy = maximum_buy.npc.value().to_le_bytes().to_vec();
    expected_buy.extend_from_slice(&valid);
    assert_eq!(
        maximum_buy
            .encoded_body_len()
            .expect("maximum native buy body length is representable"),
        5_062
    );
    assert_eq!(
        maximum_buy
            .encode_body()
            .expect("maximum native buy body remains encodable"),
        expected_buy
    );
    assert_eq!(
        CmsgPetitionBuy::decode_body(&expected_buy).expect("maximum native buy body decodes"),
        maximum_buy,
        "native maximum buy body includes vendor GUID before full petition record"
    );

    let decoded = SmsgPetitionQueryResponse::decode_body(&valid)
        .expect("native maximum NUL-inclusive string capacities decode");
    assert_eq!(decoded.petition.title.as_bytes().len(), 255);
    assert_eq!(decoded.petition.body_text.as_bytes().len(), 4_095);
    assert!(
        decoded
            .petition
            .choice_texts
            .iter()
            .all(|choice| choice.as_bytes().len() == 63)
    );

    let mut overlong_title = valid.clone();
    overlong_title.insert(12 + 255, b'A');
    assert!(SmsgPetitionQueryResponse::decode_body(&overlong_title).is_err());

    let mut overlong_body = valid.clone();
    overlong_body.insert(12 + 256 + 4_095, b'B');
    assert!(SmsgPetitionQueryResponse::decode_body(&overlong_body).is_err());

    let mut overlong_choice = valid;
    overlong_choice.insert(12 + 256 + 4_096 + 50 + 63, b'C');
    assert!(SmsgPetitionQueryResponse::decode_body(&overlong_choice).is_err());

    assert!(matches!(
        PetitionTitle::try_from_bytes(&vec![b'A'; 256]),
        Err(GuildError::OutOfRange {
            field: "petition title",
            maximum: 255,
            ..
        })
    ));
    assert!(matches!(
        PetitionBodyText::try_from_bytes(&vec![b'B'; 4_096]),
        Err(GuildError::OutOfRange {
            field: "petition body text",
            maximum: 4_095,
            ..
        })
    ));
    assert!(matches!(
        PetitionChoiceText::try_from_bytes(&[b'C'; 64]),
        Err(GuildError::OutOfRange {
            field: "petition choice text",
            maximum: 63,
            ..
        })
    ));

    let overlong_title = WireCString::try_from_bytes(&vec![b'A'; 256])
        .expect("test input can form an unrestricted wire CString");
    assert!(matches!(
        PetitionTitle::try_from(overlong_title),
        Err(GuildError::OutOfRange {
            field: "petition title",
            maximum: 255,
            ..
        })
    ));
    let overlong_body = WireCString::try_from_bytes(&vec![b'B'; 4_096])
        .expect("test input can form an unrestricted wire CString");
    assert!(matches!(
        PetitionBodyText::try_from(overlong_body),
        Err(GuildError::OutOfRange {
            field: "petition body text",
            maximum: 4_095,
            ..
        })
    ));
    let overlong_choice = WireCString::try_from_bytes(&[b'C'; 64])
        .expect("test input can form an unrestricted wire CString");
    assert!(matches!(
        PetitionChoiceText::try_from(overlong_choice),
        Err(GuildError::OutOfRange {
            field: "petition choice text",
            maximum: 63,
            ..
        })
    ));
}

#[test]
fn petition_rename_preserves_raw_cstrings_past_native_action_buffer() {
    for (case, byte, name_length) in [
        ("S048-02C1-RENAME-95", b'R', 95),
        ("S048-02C1-RENAME-96", b'S', 96),
    ] {
        let name_bytes = vec![byte; name_length];
        let rename = MsgPetitionRename {
            petition: guid(0x0102_0304_0506_0708),
            new_name: raw_string(&name_bytes),
        };
        let mut expected = vec![0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01];
        expected.extend_from_slice(&name_bytes);
        expected.push(0);

        check_fixture(
            case,
            &expected,
            &rename,
            MsgPetitionRename::decode_body,
            MsgPetitionRename::encode_body,
            MsgPetitionRename::encoded_body_len,
        );
        check_prefixes(case, &expected, MsgPetitionRename::decode_body);
        check_suffix(case, &expected, MsgPetitionRename::decode_body);
    }
}

#[test]
fn petition_count_boundaries_and_mismatches_are_checked() {
    let entry = PetitionShowlistEntry {
        index: 0,
        charter_entry: 0,
        display_id: 0,
        cost: 0,
        charter_type: 0,
        required_signatures: 0,
    };
    let maximum_showlist =
        SmsgPetitionShowlist::try_new(guid(0x0102_0304_0506_0708), vec![entry; 10])
            .expect("ten petition entries fit the native client array");
    let maximum_showlist_bytes = fixture!("smsg-showlist-maximum-10.hex");
    check_fixture(
        "S048-01BC-SC-SHOWLIST-MAX-10",
        &maximum_showlist_bytes,
        &maximum_showlist,
        SmsgPetitionShowlist::decode_body,
        SmsgPetitionShowlist::encode_body,
        SmsgPetitionShowlist::encoded_body_len,
    );
    assert_eq!(maximum_showlist_bytes.len(), 249);
    assert_eq!(
        maximum_showlist_bytes.get(8),
        Some(&10),
        "maximum safe list count is ten"
    );
    assert_eq!(
        SmsgPetitionShowlist::decode_body(&maximum_showlist_bytes)
            .expect("ten complete fixed records decode")
            .petitions()
            .len(),
        10
    );
    assert!(matches!(
        SmsgPetitionShowlist::try_new(guid(0), vec![entry; 11]),
        Err(GuildError::OutOfRange {
            actual: 11,
            maximum: 10,
            ..
        })
    ));
    let count_eleven = fixture!("smsg-showlist-count-11.hex");
    assert!(matches!(
        SmsgPetitionShowlist::decode_body(&count_eleven),
        Err(GuildError::OutOfRange {
            actual: 11,
            maximum: 10,
            ..
        })
    ));
    assert!(
        matches!(
            SmsgPetitionShowlist::decode_body(&count_eleven[..9]),
            Err(GuildError::OutOfRange {
                actual: 11,
                maximum: 10,
                ..
            })
        ),
        "over-limit count is rejected before entry-feasibility checks"
    );

    assert!(matches!(
        SmsgPetitionShowSignatures::try_new(
            guid(0),
            guid(1),
            0,
            vec![
                PetitionSignature {
                    signer: guid(0),
                    unknown: 0,
                };
                256
            ],
        ),
        Err(GuildError::OutOfRange { maximum: 255, .. })
    ));

    let mut mismatched_count = fixture!("smsg-signatures-empty.hex");
    let count = mismatched_count
        .get_mut(20)
        .expect("signature count byte follows 20-byte prefix");
    *count = u8::MAX;
    assert!(SmsgPetitionShowSignatures::decode_body(&mismatched_count).is_err());

    let mut extra_signature = fixture!("smsg-signatures-empty.hex");
    extra_signature.extend_from_slice(&[0; 12]);
    assert!(SmsgPetitionShowSignatures::decode_body(&extra_signature).is_err());
}

#[test]
fn maximum_signature_count_matches_independent_exact_bytes() {
    let maximum_signatures: Vec<PetitionSignature> = (0..u8::MAX)
        .map(|index| PetitionSignature {
            signer: guid(0x3132_3334_3536_3700 | u64::from(index)),
            unknown: 0xA1B2_C300 | u32::from(index),
        })
        .collect();
    let expected = SmsgPetitionShowSignatures::try_new(
        guid(0x0102_0304_0506_0708),
        guid(0x1112_1314_1516_1718),
        0x2122_2324,
        maximum_signatures,
    )
    .expect("all values representable by native signature count remain valid");
    let bytes = fixture!("smsg-signatures-maximum-255.hex");
    check_fixture(
        "S048-01BF-SC-SIGNATURES-MAX-255",
        &bytes,
        &expected,
        SmsgPetitionShowSignatures::decode_body,
        SmsgPetitionShowSignatures::encode_body,
        SmsgPetitionShowSignatures::encoded_body_len,
    );
    check_prefixes(
        "maximum-count SMSG_PETITION_SHOW_SIGNATURES",
        &bytes,
        SmsgPetitionShowSignatures::decode_body,
    );
    check_suffix(
        "maximum-count SMSG_PETITION_SHOW_SIGNATURES",
        &bytes,
        SmsgPetitionShowSignatures::decode_body,
    );
    assert_eq!(bytes.len(), 3_081);
    assert_eq!(
        bytes.get(20),
        Some(&u8::MAX),
        "maximum independent fixture carries native u8 count 255"
    );
    assert_eq!(
        SmsgPetitionShowSignatures::decode_body(&bytes)
            .expect("255 complete signature records decode")
            .signatures()
            .len(),
        255
    );
}

#[test]
fn arbitrary_inputs_never_panic_and_successes_reencode_exactly() {
    proptest!(|(input in prop::collection::vec(any::<u8>(), 0..4096))| {
        check_arbitrary_codec(
            &input,
            CmsgPetitionShowlist::decode_body,
            CmsgPetitionShowlist::encode_body,
            CmsgPetitionShowlist::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgPetitionShowlist::decode_body,
            SmsgPetitionShowlist::encode_body,
            SmsgPetitionShowlist::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgPetitionBuy::decode_body,
            CmsgPetitionBuy::encode_body,
            CmsgPetitionBuy::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgPetitionShowSignatures::decode_body,
            CmsgPetitionShowSignatures::encode_body,
            CmsgPetitionShowSignatures::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgPetitionShowSignatures::decode_body,
            SmsgPetitionShowSignatures::encode_body,
            SmsgPetitionShowSignatures::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgPetitionSign::decode_body,
            CmsgPetitionSign::encode_body,
            CmsgPetitionSign::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgPetitionSignResults::decode_body,
            SmsgPetitionSignResults::encode_body,
            SmsgPetitionSignResults::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            MsgPetitionDecline::decode_body,
            MsgPetitionDecline::encode_body,
            MsgPetitionDecline::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgOfferPetition::decode_body,
            CmsgOfferPetition::encode_body,
            CmsgOfferPetition::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgTurnInPetition::decode_body,
            CmsgTurnInPetition::encode_body,
            CmsgTurnInPetition::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgTurnInPetitionResults::decode_body,
            SmsgTurnInPetitionResults::encode_body,
            SmsgTurnInPetitionResults::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            CmsgPetitionQuery::decode_body,
            CmsgPetitionQuery::encode_body,
            CmsgPetitionQuery::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgPetitionQueryResponse::decode_body,
            SmsgPetitionQueryResponse::encode_body,
            SmsgPetitionQueryResponse::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            MsgTabardVendorActivate::decode_body,
            MsgTabardVendorActivate::encode_body,
            MsgTabardVendorActivate::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            MsgPetitionRename::decode_body,
            MsgPetitionRename::encode_body,
            MsgPetitionRename::encoded_body_len,
        );
        check_arbitrary_codec(
            &input,
            SmsgOfferPetitionError::decode_body,
            SmsgOfferPetitionError::encode_body,
            SmsgOfferPetitionError::encoded_body_len,
        );
    });
}
