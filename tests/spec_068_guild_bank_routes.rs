//! SPEC-068 typed dispatch coverage for SPEC-047 guild-bank messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 14] = [
    (
        0x03E6,
        "CMSG_GUILD_BANKER_ACTIVATE",
        include_str!("fixtures/spec_047/cmsg-activate-true.hex"),
    ),
    (
        0x03E7,
        "CMSG_GUILD_BANK_QUERY_TAB",
        include_str!("fixtures/spec_047/cmsg-query-tab.hex"),
    ),
    (
        0x03E9,
        "CMSG_GUILD_BANK_SWAP_ITEMS bank-to-bank",
        include_str!("fixtures/spec_047/cmsg-swap-bank-to-bank.hex"),
    ),
    (
        0x03E9,
        "CMSG_GUILD_BANK_SWAP_ITEMS raw unknown2",
        include_str!("fixtures/spec_047/cmsg-swap-bank-to-bank-unknown2-raw.hex"),
    ),
    (
        0x03E9,
        "CMSG_GUILD_BANK_SWAP_ITEMS inventory manual",
        include_str!("fixtures/spec_047/cmsg-swap-inventory-manual.hex"),
    ),
    (
        0x03E9,
        "CMSG_GUILD_BANK_SWAP_ITEMS inventory automatic",
        include_str!("fixtures/spec_047/cmsg-swap-inventory-automatic.hex"),
    ),
    (
        0x03EA,
        "CMSG_GUILD_BANK_BUY_TAB",
        include_str!("fixtures/spec_047/cmsg-buy-tab.hex"),
    ),
    (
        0x03EB,
        "CMSG_GUILD_BANK_UPDATE_TAB",
        include_str!("fixtures/spec_047/cmsg-update-tab-raw-name.hex"),
    ),
    (
        0x03EC,
        "CMSG_GUILD_BANK_DEPOSIT_MONEY",
        include_str!("fixtures/spec_047/cmsg-deposit-money-max.hex"),
    ),
    (
        0x03ED,
        "CMSG_GUILD_BANK_WITHDRAW_MONEY",
        include_str!("fixtures/spec_047/cmsg-withdraw-money-zero.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY C→S",
        include_str!("fixtures/spec_047/msg-log-query-client.hex"),
    ),
    (
        0x03FE,
        "MSG_GUILD_BANK_MONEY_WITHDRAWN C→S",
        include_str!("fixtures/spec_047/msg-money-withdrawn-client-empty.hex"),
    ),
    (
        0x040A,
        "MSG_QUERY_GUILD_BANK_TEXT C→S",
        include_str!("fixtures/spec_047/msg-bank-text-query-client.hex"),
    ),
    (
        0x040B,
        "CMSG_SET_GUILD_BANK_TEXT",
        include_str!("fixtures/spec_047/cmsg-set-bank-text-raw.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 16] = [
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST minimal",
        include_str!("fixtures/spec_047/smsg-list-minimal.hex"),
    ),
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST zero tab and slot counts",
        include_str!("fixtures/spec_047/smsg-list-zero-tab-slot-counts.hex"),
    ),
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST tabs and items",
        include_str!("fixtures/spec_047/smsg-list-tab-and-items.hex"),
    ),
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST random property zero",
        include_str!("fixtures/spec_047/smsg-list-item-random-property-zero.hex"),
    ),
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST nonzero tab",
        include_str!("fixtures/spec_047/smsg-list-nonzero-tab-no-tab-records.hex"),
    ),
    (
        0x03E8,
        "SMSG_GUILD_BANK_LIST native string capacities",
        include_str!("fixtures/spec_047/smsg-list-native-string-capacity.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event forms",
        include_str!("fixtures/spec_047/msg-log-query-server-types.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY zero entries",
        include_str!("fixtures/spec_047/msg-log-query-server-zero-entries.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event 4",
        include_str!("fixtures/spec_047/msg-log-query-server-event-4.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event 5",
        include_str!("fixtures/spec_047/msg-log-query-server-event-5.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event 6",
        include_str!("fixtures/spec_047/msg-log-query-server-event-6.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event 7",
        include_str!("fixtures/spec_047/msg-log-query-server-event-7.hex"),
    ),
    (
        0x03EE,
        "MSG_GUILD_BANK_LOG_QUERY event 8",
        include_str!("fixtures/spec_047/msg-log-query-server-event-8.hex"),
    ),
    (
        0x03FE,
        "MSG_GUILD_BANK_MONEY_WITHDRAWN S→C",
        include_str!("fixtures/spec_047/msg-money-withdrawn-server.hex"),
    ),
    (
        0x040A,
        "MSG_QUERY_GUILD_BANK_TEXT S→C raw string",
        include_str!("fixtures/spec_047/msg-bank-text-query-server-raw.hex"),
    ),
    (
        0x040A,
        "MSG_QUERY_GUILD_BANK_TEXT S→C native string capacity",
        include_str!("fixtures/spec_047/msg-bank-text-native-string-capacity.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-047 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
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
fn admitted_guild_bank_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_name, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-047 client fixture routes through its owner codec");
        assert!(
            client_variant_matches(raw_opcode, &decoded),
            "{fixture_name}"
        );
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed guild-bank client body re-encodes"),
            body,
            "{fixture_name}"
        );
    }
}

#[test]
fn admitted_guild_bank_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_name, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-047 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("guild-bank fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "{fixture_name}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed guild-bank server body re-encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("guild-bank body ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(
            server_variant_matches(
                raw_opcode,
                sequence.first().expect("guild-bank child exists")
            ),
            "{fixture_name}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
