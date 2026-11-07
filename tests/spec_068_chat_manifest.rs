//! Manifest-driven SPEC-044 public-dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and referenced fixture literals are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{ServerWorldMessage, decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const MANIFEST_HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";
const FIXTURES: [(&str, &str, &str); 24] = [
    (
        "S044-008C-CS-GUILD-DEMOTE",
        "tests/fixtures/spec_044/cmsg-guild-demote.hex",
        include_str!("fixtures/spec_044/cmsg-guild-demote.hex"),
    ),
    (
        "S044-0095-CS-MESSAGECHAT-SAY",
        "tests/fixtures/spec_044/messagechat-say.hex",
        include_str!("fixtures/spec_044/messagechat-say.hex"),
    ),
    (
        "S044-0097-CS-JOIN-CHANNEL",
        "tests/fixtures/spec_044/cmsg-join-channel.hex",
        include_str!("fixtures/spec_044/cmsg-join-channel.hex"),
    ),
    (
        "S044-0098-CS-LEAVE-CHANNEL",
        "tests/fixtures/spec_044/cmsg-leave-channel.hex",
        include_str!("fixtures/spec_044/cmsg-leave-channel.hex"),
    ),
    (
        "S044-0102-CS-EMOTE-RAW",
        "tests/fixtures/spec_044/emote-raw.hex",
        include_str!("fixtures/spec_044/emote-raw.hex"),
    ),
    (
        "S044-0104-CS-TEXT-EMOTE-RAW",
        "tests/fixtures/spec_044/text-emote-raw.hex",
        include_str!("fixtures/spec_044/text-emote-raw.hex"),
    ),
    (
        "S044-0225-CS-CHAT-IGNORED",
        "tests/fixtures/spec_044/cmsg-chat-ignored.hex",
        include_str!("fixtures/spec_044/cmsg-chat-ignored.hex"),
    ),
    (
        "S044-0331-CS-CHAT-FILTERED-RAW",
        "tests/fixtures/spec_044/chat-filtered-target-raw.hex",
        include_str!("fixtures/spec_044/chat-filtered-target-raw.hex"),
    ),
    (
        "S044-0096-SC-MESSAGECHAT-STANDARD-RAW",
        "tests/fixtures/spec_044/smsg-messagechat-standard-raw.hex",
        include_str!("fixtures/spec_044/smsg-messagechat-standard-raw.hex"),
    ),
    (
        "S044-0103-SC-SERVER-EMOTE-RAW",
        "tests/fixtures/spec_044/server-emote-raw.hex",
        include_str!("fixtures/spec_044/server-emote-raw.hex"),
    ),
    (
        "S044-0105-SC-TEXT-EMOTE-CONTENT-COUNT",
        "tests/fixtures/spec_044/server-text-emote-content-count.hex",
        include_str!("fixtures/spec_044/server-text-emote-content-count.hex"),
    ),
    (
        "S044-01CB-SC-NOTIFICATION",
        "tests/fixtures/spec_044/smsg-notification.hex",
        include_str!("fixtures/spec_044/smsg-notification.hex"),
    ),
    (
        "S044-0219-SC-WRONG-FACTION-EMPTY",
        "tests/fixtures/spec_044/smsg-chat-wrong-faction.hex",
        include_str!("fixtures/spec_044/smsg-chat-wrong-faction.hex"),
    ),
    (
        "S044-0291-SC-SERVER-MESSAGE",
        "tests/fixtures/spec_044/smsg-server-message.hex",
        include_str!("fixtures/spec_044/smsg-server-message.hex"),
    ),
    (
        "S044-0299-SC-CHAT-NOT-IN-PARTY-RAW",
        "tests/fixtures/spec_044/chat-not-in-party-error-raw.hex",
        include_str!("fixtures/spec_044/chat-not-in-party-error-raw.hex"),
    ),
    (
        "S044-02A9-SC-PLAYER-NOT-FOUND",
        "tests/fixtures/spec_044/smsg-chat-player-not-found.hex",
        include_str!("fixtures/spec_044/smsg-chat-player-not-found.hex"),
    ),
    (
        "S044-02FD-SC-CHAT-RESTRICTED-YELL",
        "tests/fixtures/spec_044/smsg-chat-restricted.hex",
        include_str!("fixtures/spec_044/smsg-chat-restricted.hex"),
    ),
    (
        "S044-0332-SC-EXPECTED-SPAM-RECORDS-TWO-RAW",
        "tests/fixtures/spec_044/expected-spam-records-two-raw.hex",
        include_str!("fixtures/spec_044/expected-spam-records-two-raw.hex"),
    ),
    (
        "S044-033A-SC-DEFENSE-MESSAGE",
        "tests/fixtures/spec_044/smsg-defense-message.hex",
        include_str!("fixtures/spec_044/smsg-defense-message.hex"),
    ),
    (
        "S044-033D-SC-MOTD-TWO-LINES",
        "tests/fixtures/spec_044/smsg-motd-two-lines.hex",
        include_str!("fixtures/spec_044/smsg-motd-two-lines.hex"),
    ),
    (
        "S044-03B3-SC-GM-MESSAGECHAT-OTHER",
        "tests/fixtures/spec_044/smsg-gm-messagechat-other.hex",
        include_str!("fixtures/spec_044/smsg-gm-messagechat-other.hex"),
    ),
    (
        "S044-03F0-SC-USERLIST-ADD",
        "tests/fixtures/spec_044/smsg-userlist-add.hex",
        include_str!("fixtures/spec_044/smsg-userlist-add.hex"),
    ),
    (
        "S044-03F1-SC-USERLIST-REMOVE",
        "tests/fixtures/spec_044/smsg-userlist-remove.hex",
        include_str!("fixtures/spec_044/smsg-userlist-remove.hex"),
    ),
    (
        "S044-03F2-SC-USERLIST-UPDATE",
        "tests/fixtures/spec_044/smsg-userlist-update.hex",
        include_str!("fixtures/spec_044/smsg-userlist-update.hex"),
    ),
];

fn fixture(id: &str) -> (&'static str, Vec<u8>) {
    let (_, path, literal) = FIXTURES
        .iter()
        .find(|(fixture_id, _, _)| *fixture_id == id)
        .expect("manifest fixture ID is listed in the SPEC-044 fixture table");
    let bytes = literal
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect();
    (path, bytes)
}

fn client_descriptor(opcode: u32) -> (&'static str, &'static str) {
    match opcode {
        0x008C => (
            "wrath_protocol::world::messages::chat::CmsgGuildDemote",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildDemote",
        ),
        0x0095 => (
            "wrath_protocol::world::messages::chat::CmsgMessageChat",
            "wrath_protocol::world::framing::ClientWorldMessage::MessageChat",
        ),
        0x0097 => (
            "wrath_protocol::world::messages::chat::CmsgJoinChannel",
            "wrath_protocol::world::framing::ClientWorldMessage::JoinChannel",
        ),
        0x0098 => (
            "wrath_protocol::world::messages::chat::CmsgLeaveChannel",
            "wrath_protocol::world::framing::ClientWorldMessage::LeaveChannel",
        ),
        0x0102 => (
            "wrath_protocol::world::messages::chat::CmsgEmote",
            "wrath_protocol::world::framing::ClientWorldMessage::Emote",
        ),
        0x0104 => (
            "wrath_protocol::world::messages::chat::CmsgTextEmote",
            "wrath_protocol::world::framing::ClientWorldMessage::TextEmote",
        ),
        0x0225 => (
            "wrath_protocol::world::messages::chat::CmsgChatIgnored",
            "wrath_protocol::world::framing::ClientWorldMessage::ChatIgnored",
        ),
        0x0331 => (
            "wrath_protocol::world::messages::chat::CmsgChatFiltered",
            "wrath_protocol::world::framing::ClientWorldMessage::ChatFiltered",
        ),
        _ => panic!("unexpected SPEC-044 client opcode {opcode:#06X}"),
    }
}

fn server_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x0096 => (
            "wrath_protocol::world::messages::chat::SmsgMessageChat",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgMessageChat",
        ),
        0x0103 => (
            "wrath_protocol::world::messages::chat::SmsgEmote",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgEmote",
        ),
        0x0105 => (
            "wrath_protocol::world::messages::chat::SmsgTextEmote",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgTextEmote",
        ),
        0x01CB => (
            "wrath_protocol::world::messages::chat::SmsgNotification",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgNotification",
        ),
        0x0219 => (
            "wrath_protocol::world::messages::chat::SmsgChatWrongFaction",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgChatWrongFaction",
        ),
        0x0291 => (
            "wrath_protocol::world::messages::chat::SmsgServerMessage",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgServerMessage",
        ),
        0x0299 => (
            "wrath_protocol::world::messages::chat::SmsgChatNotInParty",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgChatNotInParty",
        ),
        0x02A9 => (
            "wrath_protocol::world::messages::chat::SmsgChatPlayerNotFound",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgChatPlayerNotFound",
        ),
        0x02FD => (
            "wrath_protocol::world::messages::chat::SmsgChatRestricted",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgChatRestricted",
        ),
        0x0332 => (
            "wrath_protocol::world::messages::chat::SmsgExpectedSpamRecords",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgExpectedSpamRecords",
        ),
        0x033A => (
            "wrath_protocol::world::messages::chat::SmsgDefenseMessage",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgDefenseMessage",
        ),
        0x033D => (
            "wrath_protocol::world::messages::chat::SmsgMotd",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgMotd",
        ),
        0x03B3 => (
            "wrath_protocol::world::messages::chat::SmsgGmMessageChat",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGmMessageChat",
        ),
        0x03F0 => (
            "wrath_protocol::world::messages::chat::SmsgUserlistAdd",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUserlistAdd",
        ),
        0x03F1 => (
            "wrath_protocol::world::messages::chat::SmsgUserlistRemove",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUserlistRemove",
        ),
        0x03F2 => (
            "wrath_protocol::world::messages::chat::SmsgUserlistUpdate",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUserlistUpdate",
        ),
        _ => panic!("unexpected SPEC-044 server opcode {opcode:#06X}"),
    }
}

#[test]
fn every_spec_044_manifest_direction_dispatches_its_owner_fixture() {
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
        if fields.get(6) != Some(&"SPEC-044") {
            continue;
        }
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let opcode_value = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let fixture_refs: Vec<&str> = fields[9].split(';').collect();
        assert_eq!(fixture_refs.len(), 1, "one canonical route witness per row");
        let (fixture_id, fixture_path) = fixture_refs[0]
            .split_once('@')
            .expect("manifest fixture ref has ID and path");
        let (expected_path, body) = fixture(fixture_id);
        assert_eq!(fixture_path, expected_path);

        match fields[3] {
            "C2S" => {
                assert_eq!(fields[1], "32");
                let (payload_type, dispatch_variant) = client_descriptor(opcode_value);
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                let opcode = ClientOpcode::new(opcode_value);
                let message = decode_client_body(opcode, &body, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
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
                let opcode_value = u16::try_from(opcode_value).expect("server opcode fits u16");
                let (payload_type, dispatch_variant) = server_descriptor(opcode_value);
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                let opcode = ServerOpcode::new(opcode_value);
                let message = decode_server_body(opcode, &body, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let ServerWorldMessage::Payload(payload) = &message else {
                    panic!("chat fixture decodes as one typed payload");
                };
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
            direction => panic!("unexpected SPEC-044 direction {direction}"),
        }
    }
    assert_eq!((client_count, server_count), (8, 16));
}
