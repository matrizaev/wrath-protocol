//! Manifest-driven SPEC-047 public-dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, ServerWorldPayload, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const MANIFEST_HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";
const FIXTURES: [(&str, &str, &str); 15] = [
    (
        "S047-03E6-CS-ACTIVATION-TRUE-READ",
        "tests/fixtures/spec_047/cmsg-activate-true.hex",
        include_str!("fixtures/spec_047/cmsg-activate-true.hex"),
    ),
    (
        "S047-03E7-CS-TAB-QUERY-READ",
        "tests/fixtures/spec_047/cmsg-query-tab.hex",
        include_str!("fixtures/spec_047/cmsg-query-tab.hex"),
    ),
    (
        "S047-03E9-CS-SWAP-BANK-TO-BANK-READ",
        "tests/fixtures/spec_047/cmsg-swap-bank-to-bank.hex",
        include_str!("fixtures/spec_047/cmsg-swap-bank-to-bank.hex"),
    ),
    (
        "S047-03EA-CS-BUY-TAB-READ",
        "tests/fixtures/spec_047/cmsg-buy-tab.hex",
        include_str!("fixtures/spec_047/cmsg-buy-tab.hex"),
    ),
    (
        "S047-03EB-CS-UPDATE-TAB-RAW-STRINGS-READ",
        "tests/fixtures/spec_047/cmsg-update-tab-raw-name.hex",
        include_str!("fixtures/spec_047/cmsg-update-tab-raw-name.hex"),
    ),
    (
        "S047-03EC-CS-DEPOSIT-MAX-READ",
        "tests/fixtures/spec_047/cmsg-deposit-money-max.hex",
        include_str!("fixtures/spec_047/cmsg-deposit-money-max.hex"),
    ),
    (
        "S047-03ED-CS-WITHDRAW-ZERO-READ",
        "tests/fixtures/spec_047/cmsg-withdraw-money-zero.hex",
        include_str!("fixtures/spec_047/cmsg-withdraw-money-zero.hex"),
    ),
    (
        "S047-03EE-CS-LOG-QUERY-READ",
        "tests/fixtures/spec_047/msg-log-query-client.hex",
        include_str!("fixtures/spec_047/msg-log-query-client.hex"),
    ),
    (
        "S047-03FE-CS-EMPTY-QUERY-READ",
        "tests/fixtures/spec_047/msg-money-withdrawn-client-empty.hex",
        include_str!("fixtures/spec_047/msg-money-withdrawn-client-empty.hex"),
    ),
    (
        "S047-040A-CS-TEXT-QUERY-READ",
        "tests/fixtures/spec_047/msg-bank-text-query-client.hex",
        include_str!("fixtures/spec_047/msg-bank-text-query-client.hex"),
    ),
    (
        "S047-040B-CS-SET-TEXT-RAW-READ",
        "tests/fixtures/spec_047/cmsg-set-bank-text-raw.hex",
        include_str!("fixtures/spec_047/cmsg-set-bank-text-raw.hex"),
    ),
    (
        "S047-03E8-SC-LIST-MINIMAL-READ",
        "tests/fixtures/spec_047/smsg-list-minimal.hex",
        include_str!("fixtures/spec_047/smsg-list-minimal.hex"),
    ),
    (
        "S047-03EE-SC-LOG-EVENT-FORMS-READ",
        "tests/fixtures/spec_047/msg-log-query-server-types.hex",
        include_str!("fixtures/spec_047/msg-log-query-server-types.hex"),
    ),
    (
        "S047-03FE-SC-REMAINING-AMOUNT-READ",
        "tests/fixtures/spec_047/msg-money-withdrawn-server.hex",
        include_str!("fixtures/spec_047/msg-money-withdrawn-server.hex"),
    ),
    (
        "S047-040A-SC-TEXT-RAW-READ",
        "tests/fixtures/spec_047/msg-bank-text-query-server-raw.hex",
        include_str!("fixtures/spec_047/msg-bank-text-query-server-raw.hex"),
    ),
];

fn fixture(id: &str) -> (&'static str, Vec<u8>) {
    let (_, path, literal) = FIXTURES
        .iter()
        .find(|(fixture_id, _, _)| *fixture_id == id)
        .expect("manifest fixture ID is listed in the SPEC-047 fixture table");
    let body = literal
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect();
    (path, body)
}

fn client_descriptor(opcode: u32) -> (&'static str, &'static str) {
    match opcode {
        0x03E6 => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankerActivate",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankerActivate",
        ),
        0x03E7 => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankQueryTab",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankQueryTab",
        ),
        0x03E9 => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankSwapItems",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankSwapItems",
        ),
        0x03EA => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankBuyTab",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankBuyTab",
        ),
        0x03EB => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankUpdateTab",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankUpdateTab",
        ),
        0x03EC => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankDepositMoney",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankDepositMoney",
        ),
        0x03ED => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankWithdrawMoney",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankWithdrawMoney",
        ),
        0x03EE => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankLogQuery",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankLogQueryClient",
        ),
        0x03FE => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankMoneyWithdrawn",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankMoneyWithdrawnClient",
        ),
        0x040A => (
            "wrath_protocol::world::messages::guild::CmsgGuildBankTextQuery",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildBankTextQueryClient",
        ),
        0x040B => (
            "wrath_protocol::world::messages::guild::CmsgSetGuildBankText",
            "wrath_protocol::world::framing::ClientWorldMessage::SetGuildBankText",
        ),
        _ => panic!("unexpected SPEC-047 client opcode {opcode:#06X}"),
    }
}

fn server_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x03E8 => (
            "wrath_protocol::world::messages::guild::SmsgGuildBankList",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildBankList",
        ),
        0x03EE => (
            "wrath_protocol::world::messages::guild::SmsgGuildBankLogQuery",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildBankLogQuery",
        ),
        0x03FE => (
            "wrath_protocol::world::messages::guild::SmsgGuildBankMoneyWithdrawn",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildBankMoneyWithdrawn",
        ),
        0x040A => (
            "wrath_protocol::world::messages::guild::SmsgGuildBankTextQuery",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildBankTextQuery",
        ),
        _ => panic!("unexpected SPEC-047 server opcode {opcode:#06X}"),
    }
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x03E6 => matches!(message, ClientWorldMessage::GuildBankerActivate(_)),
        0x03E7 => matches!(message, ClientWorldMessage::GuildBankQueryTab(_)),
        0x03E9 => matches!(message, ClientWorldMessage::GuildBankSwapItems(_)),
        0x03EA => matches!(message, ClientWorldMessage::GuildBankBuyTab(_)),
        0x03EB => matches!(message, ClientWorldMessage::GuildBankUpdateTab(_)),
        0x03EC => matches!(message, ClientWorldMessage::GuildBankDepositMoney(_)),
        0x03ED => matches!(message, ClientWorldMessage::GuildBankWithdrawMoney(_)),
        0x03EE => matches!(message, ClientWorldMessage::GuildBankLogQueryClient(_)),
        0x03FE => matches!(
            message,
            ClientWorldMessage::GuildBankMoneyWithdrawnClient(_)
        ),
        0x040A => matches!(message, ClientWorldMessage::GuildBankTextQueryClient(_)),
        0x040B => matches!(message, ClientWorldMessage::SetGuildBankText(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x03E8 => matches!(payload, ServerWorldPayload::SmsgGuildBankList(_)),
        0x03EE => matches!(payload, ServerWorldPayload::SmsgGuildBankLogQuery(_)),
        0x03FE => matches!(payload, ServerWorldPayload::SmsgGuildBankMoneyWithdrawn(_)),
        0x040A => matches!(payload, ServerWorldPayload::SmsgGuildBankTextQuery(_)),
        _ => false,
    }
}

#[test]
fn every_spec_047_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(MANIFEST_HEADER));

    let mut client_count = 0;
    let mut server_count = 0;
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.get(6) != Some(&"SPEC-047") {
            continue;
        }
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let opcode = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let refs: Vec<&str> = fields[9].split(';').collect();
        assert_eq!(refs.len(), 1);
        let (fixture_id, fixture_path) = refs[0]
            .split_once('@')
            .expect("manifest fixture ref has ID and path");
        let (expected_path, body) = fixture(fixture_id);
        assert_eq!(fixture_path, expected_path);

        match fields[3] {
            "C2S" => {
                assert_eq!(fields[1], "32");
                let (payload_type, dispatch_variant) = client_descriptor(opcode);
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                let opcode = ClientOpcode::new(opcode);
                let message = decode_client_body(opcode, &body, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                assert!(client_variant_matches(opcode.value(), &message));
                let variant = dispatch_variant
                    .rsplit("::")
                    .next()
                    .expect("dispatch variant path is nonempty");
                assert!(format!("{message:?}").contains(&format!("{variant}(")));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest client message encodes"),
                    body
                );
                client_count += 1;
            }
            "S2C" => {
                assert_eq!(fields[1], "16");
                let opcode = u16::try_from(opcode).expect("server opcode fits u16");
                let (payload_type, dispatch_variant) = server_descriptor(opcode);
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                let opcode = ServerOpcode::new(opcode);
                let message = decode_server_body(opcode, &body, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let ServerWorldMessage::Payload(payload) = &message else {
                    panic!("guild-bank fixture decodes as one typed payload");
                };
                assert!(server_variant_matches(opcode.value(), payload));
                let variant = dispatch_variant
                    .rsplit("::")
                    .next()
                    .expect("dispatch variant path is nonempty");
                assert!(format!("{payload:?}").contains(&format!("{variant}(")));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest server message encodes"),
                    body
                );
                server_count += 1;
            }
            direction => panic!("unexpected SPEC-047 direction {direction}"),
        }
    }
    assert_eq!((client_count, server_count), (11, 4));
}
