//! SPEC-068 typed dispatch coverage for SPEC-044 chat and emote messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 9] = [
    (
        0x008C,
        "CMSG_GUILD_DEMOTE",
        include_str!("fixtures/spec_044/cmsg-guild-demote.hex"),
    ),
    (
        0x0095,
        "CMSG_MESSAGECHAT say",
        include_str!("fixtures/spec_044/messagechat-say.hex"),
    ),
    (
        0x0095,
        "CMSG_MESSAGECHAT throttled Battle.net form",
        include_str!("fixtures/spec_044/messagechat-battlenet-throttled.hex"),
    ),
    (
        0x0097,
        "CMSG_JOIN_CHANNEL",
        include_str!("fixtures/spec_044/cmsg-join-channel.hex"),
    ),
    (
        0x0098,
        "CMSG_LEAVE_CHANNEL",
        include_str!("fixtures/spec_044/cmsg-leave-channel.hex"),
    ),
    (
        0x0102,
        "CMSG_EMOTE",
        include_str!("fixtures/spec_044/emote-raw.hex"),
    ),
    (
        0x0104,
        "CMSG_TEXT_EMOTE",
        include_str!("fixtures/spec_044/text-emote-raw.hex"),
    ),
    (
        0x0225,
        "CMSG_CHAT_IGNORED",
        include_str!("fixtures/spec_044/cmsg-chat-ignored.hex"),
    ),
    (
        0x0331,
        "CMSG_CHAT_FILTERED",
        include_str!("fixtures/spec_044/chat-filtered-target-raw.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 23] = [
    (
        0x0096,
        "SMSG_MESSAGECHAT standard route",
        include_str!("fixtures/spec_044/smsg-messagechat-standard-raw.hex"),
    ),
    (
        0x0096,
        "SMSG_MESSAGECHAT monster route",
        include_str!("fixtures/spec_044/smsg-messagechat-monster-named-target.hex"),
    ),
    (
        0x0103,
        "SMSG_EMOTE",
        include_str!("fixtures/spec_044/server-emote-raw.hex"),
    ),
    (
        0x0105,
        "SMSG_TEXT_EMOTE content-count form",
        include_str!("fixtures/spec_044/server-text-emote-content-count.hex"),
    ),
    (
        0x0105,
        "SMSG_TEXT_EMOTE inclusive-count form",
        include_str!("fixtures/spec_044/server-text-emote-inclusive-count.hex"),
    ),
    (
        0x01CB,
        "SMSG_NOTIFICATION",
        include_str!("fixtures/spec_044/smsg-notification.hex"),
    ),
    (
        0x0219,
        "SMSG_CHAT_WRONG_FACTION empty body",
        include_str!("fixtures/spec_044/smsg-chat-wrong-faction.hex"),
    ),
    (
        0x0291,
        "SMSG_CHAT_SERVER_MESSAGE",
        include_str!("fixtures/spec_044/smsg-server-message.hex"),
    ),
    (
        0x0299,
        "SMSG_CHAT_NOT_IN_PARTY",
        include_str!("fixtures/spec_044/chat-not-in-party-error-raw.hex"),
    ),
    (
        0x02A9,
        "SMSG_CHAT_PLAYER_NOT_FOUND",
        include_str!("fixtures/spec_044/smsg-chat-player-not-found.hex"),
    ),
    (
        0x02FD,
        "SMSG_CHAT_RESTRICTED",
        include_str!("fixtures/spec_044/smsg-chat-restricted.hex"),
    ),
    (
        0x0332,
        "SMSG_EXPECTED_SPAM_RECORDS counted list",
        include_str!("fixtures/spec_044/expected-spam-records-two-raw.hex"),
    ),
    (
        0x0332,
        "SMSG_EXPECTED_SPAM_RECORDS signed-negative count",
        include_str!("fixtures/spec_044/expected-spam-records-highbit-count.hex"),
    ),
    (
        0x033A,
        "SMSG_DEFENSE_MESSAGE",
        include_str!("fixtures/spec_044/smsg-defense-message.hex"),
    ),
    (
        0x033D,
        "SMSG_MOTD counted lines",
        include_str!("fixtures/spec_044/smsg-motd-two-lines.hex"),
    ),
    (
        0x033D,
        "SMSG_MOTD signed-negative count",
        include_str!("fixtures/spec_044/smsg-motd-negative-count.hex"),
    ),
    (
        0x03B3,
        "SMSG_GM_MESSAGECHAT default route",
        include_str!("fixtures/spec_044/smsg-gm-messagechat-other.hex"),
    ),
    (
        0x03B3,
        "SMSG_GM_MESSAGECHAT foreign whisper route",
        include_str!("fixtures/spec_044/smsg-gm-messagechat-foreign-whisper.hex"),
    ),
    (
        0x03B3,
        "SMSG_GM_MESSAGECHAT battleground route",
        include_str!("fixtures/spec_044/smsg-gm-messagechat-battleground-24.hex"),
    ),
    (
        0x03B3,
        "SMSG_GM_MESSAGECHAT achievement route",
        include_str!("fixtures/spec_044/smsg-gm-messagechat-achievement-30.hex"),
    ),
    (
        0x03F0,
        "SMSG_USERLIST_ADD",
        include_str!("fixtures/spec_044/smsg-userlist-add.hex"),
    ),
    (
        0x03F1,
        "SMSG_USERLIST_REMOVE",
        include_str!("fixtures/spec_044/smsg-userlist-remove.hex"),
    ),
    (
        0x03F2,
        "SMSG_USERLIST_UPDATE",
        include_str!("fixtures/spec_044/smsg-userlist-update.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-044 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x008C => matches!(message, ClientWorldMessage::GuildDemote(_)),
        0x0095 => matches!(message, ClientWorldMessage::MessageChat(_)),
        0x0097 => matches!(message, ClientWorldMessage::JoinChannel(_)),
        0x0098 => matches!(message, ClientWorldMessage::LeaveChannel(_)),
        0x0102 => matches!(message, ClientWorldMessage::Emote(_)),
        0x0104 => matches!(message, ClientWorldMessage::TextEmote(_)),
        0x0225 => matches!(message, ClientWorldMessage::ChatIgnored(_)),
        0x0331 => matches!(message, ClientWorldMessage::ChatFiltered(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0096 => matches!(payload, ServerWorldPayload::SmsgMessageChat(_)),
        0x0103 => matches!(payload, ServerWorldPayload::SmsgEmote(_)),
        0x0105 => matches!(payload, ServerWorldPayload::SmsgTextEmote(_)),
        0x01CB => matches!(payload, ServerWorldPayload::SmsgNotification(_)),
        0x0219 => matches!(payload, ServerWorldPayload::SmsgChatWrongFaction(_)),
        0x0291 => matches!(payload, ServerWorldPayload::SmsgServerMessage(_)),
        0x0299 => matches!(payload, ServerWorldPayload::SmsgChatNotInParty(_)),
        0x02A9 => matches!(payload, ServerWorldPayload::SmsgChatPlayerNotFound(_)),
        0x02FD => matches!(payload, ServerWorldPayload::SmsgChatRestricted(_)),
        0x0332 => matches!(payload, ServerWorldPayload::SmsgExpectedSpamRecords(_)),
        0x033A => matches!(payload, ServerWorldPayload::SmsgDefenseMessage(_)),
        0x033D => matches!(payload, ServerWorldPayload::SmsgMotd(_)),
        0x03B3 => matches!(payload, ServerWorldPayload::SmsgGmMessageChat(_)),
        0x03F0 => matches!(payload, ServerWorldPayload::SmsgUserlistAdd(_)),
        0x03F1 => matches!(payload, ServerWorldPayload::SmsgUserlistRemove(_)),
        0x03F2 => matches!(payload, ServerWorldPayload::SmsgUserlistUpdate(_)),
        _ => false,
    }
}

#[test]
fn admitted_chat_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_name, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-044 client fixture routes through its owner codec");
        assert!(
            client_variant_matches(raw_opcode, &decoded),
            "{fixture_name}"
        );
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed chat client body re-encodes"),
            body,
            "{fixture_name}"
        );
    }
}

#[test]
fn admitted_chat_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_name, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-044 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("chat fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "{fixture_name}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed chat server body re-encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("chat body ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("chat child exists")),
            "{fixture_name}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
