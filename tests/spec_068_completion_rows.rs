//! SPEC-068 manifest witnesses for canonical SPEC-064 and compound envelopes.

#![expect(
    clippy::expect_used,
    reason = "manifest and fixture rows are checked-in test data"
)]
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::diagnostic::{
    CmsgBotDetected, CmsgBotDetected2, SmsgCheckForBots, SmsgCooldownCheat, SmsgTestDropRateResult,
};
use wrath_protocol::world::messages::liveness::{SmsgLogoutComplete, SmsgTriggerMovie};
use wrath_protocol::world::messages::query::SmsgItemQuerySingleResponse;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const BOT_CHECK: &str = include_str!("fixtures/spec_064/smsg-check-for-bots-raw-16.hex");
const BOT_DETECTED2: &str = include_str!("fixtures/spec_064/cmsg-bot-detected2-two-u32.hex");
const BOT_DETECTED: &str =
    include_str!("fixtures/spec_064/cmsg-bot-detected-three-bytes-digest.hex");
const COOLDOWN_CHEAT: &str = include_str!("fixtures/spec_064/smsg-cooldown-cheat-guid.hex");
const DROP_RATE_RESULT: &str =
    include_str!("fixtures/spec_064/smsg-test-drop-rate-result-cstring.hex");
const ITEM_CHEAT_RESPONSE: &str = include_str!("fixtures/spec_017/item-present.hex");
const EMPTY_MULTIPLE: &str = include_str!("fixtures/spec_068/smsg-multiple-packets-empty.hex");
const MOVIE_MULTIPLE: &str = include_str!("fixtures/spec_068/smsg-multiple-packets-one-movie.hex");
const NESTED_MULTIPLE: &str = include_str!("fixtures/spec_068/smsg-multiple-packets-nested.hex");

fn body(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture contains hexadecimal octets"))
        .collect()
}

fn manifest_row(opcode: &str) -> Vec<&'static str> {
    let mut matching = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            (fields.get(2).copied() == Some(opcode)).then_some(fields)
        });
    let row = matching.next().expect("owned opcode appears in manifest");
    assert!(
        matching.next().is_none(),
        "manifest opcode direction is unique"
    );
    row
}

fn empty_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[test]
fn client_bot_diagnostic_manifest_rows_route_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1024);
    let cases = [
        (
            "0x0017",
            "wrath_protocol::world::messages::diagnostic::CmsgBotDetected2",
            "wrath_protocol::world::framing::ClientWorldMessage::BotDetected2",
            "S064-0017-CS-TWO-U32@tests/fixtures/spec_064/cmsg-bot-detected2-two-u32.hex",
            body(BOT_DETECTED2),
            ClientWorldMessage::BotDetected2(CmsgBotDetected2 {
                first_word: 0x1234_5678,
                second_word: 0x2BD7_6673,
            }),
        ),
        (
            "0x03C0",
            "wrath_protocol::world::messages::diagnostic::CmsgBotDetected",
            "wrath_protocol::world::framing::ClientWorldMessage::BotDetected",
            "S064-03C0-CS-RAW-23@tests/fixtures/spec_064/cmsg-bot-detected-three-bytes-digest.hex",
            body(BOT_DETECTED),
            {
                let bytes = body(BOT_DETECTED);
                let (check_bytes, digest) = bytes.split_at(3);
                ClientWorldMessage::BotDetected(CmsgBotDetected {
                    check_bytes: check_bytes
                        .try_into()
                        .expect("fixture has three native sender bytes"),
                    digest: digest
                        .try_into()
                        .expect("fixture has twenty raw trailing bytes"),
                })
            },
        ),
    ];

    for (opcode, payload_type, dispatch_variant, fixture_ref, expected_body, expected_message) in
        cases
    {
        let row = manifest_row(opcode);
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "32");
        assert_eq!(row[3], "C2S");
        assert_eq!(row[4], payload_type);
        assert_eq!(row[5], dispatch_variant);
        assert_eq!(row[6], "SPEC-064");
        assert_eq!(row[7], "none");
        assert_eq!(row[9], fixture_ref);

        let raw_opcode = u32::from_str_radix(opcode.trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let decoded = decode_client_body(ClientOpcode::new(raw_opcode), &expected_body, &limits)
            .expect("source-evidenced owner fixture reaches public client dispatch");
        assert_eq!(decoded, expected_message);
        assert_eq!(decoded.opcode().value(), raw_opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client diagnostic prepares"),
            expected_body
        );
    }
}

#[test]
fn server_diagnostic_manifest_rows_route_source_evidenced_layouts() {
    let limits = WorldDecodeLimits::new(1024);
    let context = empty_context();
    let cases = [
        (
            "0x01E1",
            "wrath_protocol::world::messages::diagnostic::SmsgCooldownCheat",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCooldownCheat",
            "S064-01E1-SC-FULL-GUID@tests/fixtures/spec_064/smsg-cooldown-cheat-guid.hex",
            body(COOLDOWN_CHEAT),
            ServerWorldPayload::SmsgCooldownCheat(SmsgCooldownCheat {
                guid: Guid::new(0x0123_4567_89AB_CDEF),
            }),
        ),
        (
            "0x0295",
            "wrath_protocol::world::messages::diagnostic::SmsgTestDropRateResult",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgTestDropRateResult",
            "S064-0295-SC-RAW-CSTRING@tests/fixtures/spec_064/smsg-test-drop-rate-result-cstring.hex",
            body(DROP_RATE_RESULT),
            ServerWorldPayload::SmsgTestDropRateResult(
                SmsgTestDropRateResult::try_new(
                    WireCString::try_from_bytes(b"native drop rate")
                        .expect("synthetic source-evidenced C string is valid"),
                )
                .expect("fixture string fits native destination"),
            ),
        ),
    ];

    for (opcode, payload_type, variant, fixture_ref, expected_body, expected_payload) in cases {
        let row = manifest_row(opcode);
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "16");
        assert_eq!(row[3], "S2C");
        assert_eq!(row[4], payload_type);
        assert_eq!(row[5], variant);
        assert_eq!(row[6], "SPEC-064");
        assert_eq!(row[7], "empty");
        assert_eq!(row[9], fixture_ref);

        let raw_opcode = u16::from_str_radix(opcode.trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let decoded = decode_server_body(
            ServerOpcode::new(raw_opcode),
            &expected_body,
            &limits,
            &context,
        )
        .expect("source-evidenced diagnostic fixture reaches public server dispatch");
        assert_eq!(decoded, ServerWorldMessage::Payload(expected_payload));
        assert_eq!(decoded.opcode().value(), raw_opcode);
        assert_eq!(
            decoded
                .prepare_body(ZlibCompressionLevel::None)
                .expect("typed diagnostic server body prepares")
                .body(),
            expected_body
        );
    }
}

#[test]
fn cheat_dump_item_manifest_row_uses_native_shared_item_parser() {
    let row = manifest_row("0x039B");
    assert_eq!(row[0], "world");
    assert_eq!(row[1], "16");
    assert_eq!(row[3], "S2C");
    assert_eq!(
        row[4],
        "wrath_protocol::world::messages::query::SmsgItemQuerySingleResponse"
    );
    assert_eq!(
        row[5],
        "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCheatDumpItemsDebugOnlyResponse"
    );
    assert_eq!(row[6], "SPEC-064");
    assert_eq!(row[7], "empty");
    assert_eq!(
        row[9],
        "S017-0058-SC-PRESENT@tests/fixtures/spec_017/item-present.hex"
    );

    let expected_body = body(ITEM_CHEAT_RESPONSE);
    let item = SmsgItemQuerySingleResponse::decode_body(&expected_body)
        .expect("independent SPEC-017 item fixture decodes through shared native parser");
    let expected_payload = ServerWorldPayload::SmsgCheatDumpItemsDebugOnlyResponse(item);
    let context = empty_context();
    let limits = WorldDecodeLimits::new(1024);
    let decoded = decode_server_body(ServerOpcode::new(0x039B), &expected_body, &limits, &context)
        .expect("native shared parser route decodes cheat dump response");
    assert_eq!(decoded, ServerWorldMessage::Payload(expected_payload));
    assert_eq!(decoded.opcode().value(), 0x039B);
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("shared item response body prepares")
            .body(),
        expected_body
    );
}

#[test]
fn bot_check_manifest_row_routes_spec064_owner_fixture() {
    let row = manifest_row("0x0015");
    assert_eq!(row[0], "world");
    assert_eq!(row[1], "16");
    assert_eq!(row[3], "S2C");
    assert_eq!(
        row[4],
        "wrath_protocol::world::messages::diagnostic::SmsgCheckForBots"
    );
    assert_eq!(
        row[5],
        "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCheckForBots"
    );
    assert_eq!(row[6], "SPEC-064");
    assert_eq!(row[7], "empty");
    assert_eq!(
        row[9],
        "S064-0015-SC-RAW-16@tests/fixtures/spec_064/smsg-check-for-bots-raw-16.hex"
    );

    let limits = WorldDecodeLimits::new(1024);
    let context = empty_context();
    let expected = body(BOT_CHECK);
    let key: [u8; 16] = expected
        .as_slice()
        .try_into()
        .expect("independent fixture has native fixed width");
    let decoded = decode_server_body(ServerOpcode::new(0x0015), &expected, &limits, &context)
        .expect("SPEC-064 fixture reaches typed S→C dispatch");
    assert_eq!(
        decoded,
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgCheckForBots(SmsgCheckForBots {
            key
        }))
    );
    assert_eq!(decoded.opcode().value(), 0x0015);
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("typed bot-check payload prepares")
            .body(),
        expected
    );
}

#[test]
fn multiple_packets_manifest_row_routes_literal_compound_shapes() {
    let row = manifest_row("0x04CD");
    assert_eq!(row[0], "world");
    assert_eq!(row[1], "16");
    assert_eq!(row[3], "S2C");
    assert_eq!(
        row[4],
        "wrath_protocol::world::envelope::SmsgMultiplePackets"
    );
    assert_eq!(
        row[5],
        "wrath_protocol::world::framing::ServerWorldMessage::MultiplePackets"
    );
    assert_eq!(row[6], "SPEC-068");
    assert_eq!(row[7], "empty");
    assert_eq!(
        row[9],
        concat!(
            "S068-04CD-SC-EMPTY@tests/fixtures/spec_068/smsg-multiple-packets-empty.hex;",
            "S068-04CD-SC-ONE-MOVIE@tests/fixtures/spec_068/smsg-multiple-packets-one-movie.hex;",
            "S068-04CD-SC-NESTED@tests/fixtures/spec_068/smsg-multiple-packets-nested.hex"
        )
    );

    let limits = WorldDecodeLimits::new(1024);
    let context = empty_context();
    let movie = ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
        movie_id: 0x1234_5678,
    });
    let logout = ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new());
    let cases = [
        (
            body(EMPTY_MULTIPLE),
            SmsgMultiplePackets::try_new(vec![vec![]]).expect("empty root sequence is valid"),
        ),
        (
            body(MOVIE_MULTIPLE),
            SmsgMultiplePackets::try_new(vec![vec![movie.clone()]])
                .expect("single movie sequence is valid"),
        ),
        (
            body(NESTED_MULTIPLE),
            SmsgMultiplePackets::try_new(vec![vec![movie], vec![logout]])
                .expect("nested marker starts child sequence"),
        ),
    ];

    for (expected_body, expected_message) in cases {
        let decoded =
            decode_server_body(ServerOpcode::new(0x04CD), &expected_body, &limits, &context)
                .expect("literal compound fixture decodes through public dispatch");
        assert_eq!(
            decoded,
            ServerWorldMessage::MultiplePackets(expected_message)
        );
        assert_eq!(decoded.opcode().value(), 0x04CD);
        assert_eq!(
            decoded
                .prepare_body(ZlibCompressionLevel::None)
                .expect("typed compound body prepares")
                .body(),
            expected_body
        );
    }
}
