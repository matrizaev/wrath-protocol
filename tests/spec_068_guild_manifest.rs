//! Manifest-driven SPEC-046 public-dispatch witnesses.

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
const FIXTURES: [(&str, &str, &str); 18] = [
    (
        "S046-CS-0054-QUERY",
        "tests/fixtures/spec_046/cmsg-guild-query.hex",
        include_str!("fixtures/spec_046/cmsg-guild-query.hex"),
    ),
    (
        "S046-SHARED-NAME-X",
        "tests/fixtures/spec_046/cstring-x.hex",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        "S046-EMPTY-REQUESTS",
        "tests/fixtures/spec_046/empty.hex",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        "S046-CS-0091-MOTD",
        "tests/fixtures/spec_046/cmsg-motd.hex",
        include_str!("fixtures/spec_046/cmsg-motd.hex"),
    ),
    (
        "S046-C2S-01F1-SAVE-EMBLEM",
        "tests/fixtures/spec_046/msg-save-guild-emblem-client.hex",
        include_str!("fixtures/spec_046/msg-save-guild-emblem-client.hex"),
    ),
    (
        "S046-CS-0231-RANK",
        "tests/fixtures/spec_046/cmsg-guild-rank.hex",
        include_str!("fixtures/spec_046/cmsg-guild-rank.hex"),
    ),
    (
        "S046-CS-0234-PUBLIC-NOTE",
        "tests/fixtures/spec_046/cmsg-public-note.hex",
        include_str!("fixtures/spec_046/cmsg-public-note.hex"),
    ),
    (
        "S046-CS-0235-OFFICER-NOTE",
        "tests/fixtures/spec_046/cmsg-officer-note.hex",
        include_str!("fixtures/spec_046/cmsg-officer-note.hex"),
    ),
    (
        "S046-CS-02FC-INFO-TEXT",
        "tests/fixtures/spec_046/cmsg-info-text.hex",
        include_str!("fixtures/spec_046/cmsg-info-text.hex"),
    ),
    (
        "S046-SC-0055-QUERY-TRAILING-RANK-COUNT",
        "tests/fixtures/spec_046/smsg-guild-query-response.hex",
        include_str!("fixtures/spec_046/smsg-guild-query-response.hex"),
    ),
    (
        "S046-SC-0083-INVITE",
        "tests/fixtures/spec_046/smsg-guild-invite.hex",
        include_str!("fixtures/spec_046/smsg-guild-invite.hex"),
    ),
    (
        "S046-SC-0088-GUILD-INFO",
        "tests/fixtures/spec_046/smsg-guild-info.hex",
        include_str!("fixtures/spec_046/smsg-guild-info.hex"),
    ),
    (
        "S046-SC-008A-ROSTER-MIXED",
        "tests/fixtures/spec_046/smsg-guild-roster-mixed.hex",
        include_str!("fixtures/spec_046/smsg-guild-roster-mixed.hex"),
    ),
    (
        "S046-SC-0092-EVENT-PROMOTION",
        "tests/fixtures/spec_046/smsg-guild-event-promotion.hex",
        include_str!("fixtures/spec_046/smsg-guild-event-promotion.hex"),
    ),
    (
        "S046-SC-0093-COMMAND-RESULT",
        "tests/fixtures/spec_046/smsg-guild-command-result.hex",
        include_str!("fixtures/spec_046/smsg-guild-command-result.hex"),
    ),
    (
        "S046-S2C-01F1-EMBLEM-ERROR",
        "tests/fixtures/spec_046/msg-save-guild-emblem-server.hex",
        include_str!("fixtures/spec_046/msg-save-guild-emblem-server.hex"),
    ),
    (
        "S046-SC-03FD-PERMISSIONS",
        "tests/fixtures/spec_046/msg-guild-permissions-server.hex",
        include_str!("fixtures/spec_046/msg-guild-permissions-server.hex"),
    ),
    (
        "S046-SC-03FF-EVENT-LOG-EMPTY",
        "tests/fixtures/spec_046/msg-guild-event-log-empty.hex",
        include_str!("fixtures/spec_046/msg-guild-event-log-empty.hex"),
    ),
];

fn fixture(id: &str) -> (&'static str, Vec<u8>) {
    let (_, path, literal) = FIXTURES
        .iter()
        .find(|(fixture_id, _, _)| *fixture_id == id)
        .expect("manifest fixture ID is listed in the SPEC-046 fixture table");
    let body = literal
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect();
    (path, body)
}

fn client_descriptor(opcode: u32) -> (&'static str, &'static str) {
    match opcode {
        0x0054 => (
            "wrath_protocol::world::messages::guild::CmsgGuildQuery",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildQuery",
        ),
        0x0082 => (
            "wrath_protocol::world::messages::guild::CmsgGuildInvite",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildInvite",
        ),
        0x0084 => (
            "wrath_protocol::world::messages::guild::CmsgGuildAccept",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildAccept",
        ),
        0x0085 => (
            "wrath_protocol::world::messages::guild::CmsgGuildDecline",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildDecline",
        ),
        0x0087 => (
            "wrath_protocol::world::messages::guild::CmsgGuildInfoRequest",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildInfoRequest",
        ),
        0x0089 => (
            "wrath_protocol::world::messages::guild::CmsgGuildRosterRequest",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildRosterRequest",
        ),
        0x008B => (
            "wrath_protocol::world::messages::guild::CmsgGuildPromote",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildPromote",
        ),
        0x008D => (
            "wrath_protocol::world::messages::guild::CmsgGuildLeave",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildLeave",
        ),
        0x008E => (
            "wrath_protocol::world::messages::guild::CmsgGuildRemove",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildRemove",
        ),
        0x008F => (
            "wrath_protocol::world::messages::guild::CmsgGuildDisband",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildDisband",
        ),
        0x0090 => (
            "wrath_protocol::world::messages::guild::CmsgGuildLeader",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildLeader",
        ),
        0x0091 => (
            "wrath_protocol::world::messages::guild::CmsgGuildMotd",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildMotd",
        ),
        0x01F1 => (
            "wrath_protocol::world::messages::guild::CmsgSaveGuildEmblem",
            "wrath_protocol::world::framing::ClientWorldMessage::SaveGuildEmblemClient",
        ),
        0x0231 => (
            "wrath_protocol::world::messages::guild::CmsgGuildRank",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildRank",
        ),
        0x0232 => (
            "wrath_protocol::world::messages::guild::CmsgGuildAddRank",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildAddRank",
        ),
        0x0233 => (
            "wrath_protocol::world::messages::guild::CmsgGuildDelRank",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildDelRank",
        ),
        0x0234 => (
            "wrath_protocol::world::messages::guild::CmsgGuildSetPublicNote",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildSetPublicNote",
        ),
        0x0235 => (
            "wrath_protocol::world::messages::guild::CmsgGuildSetOfficerNote",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildSetOfficerNote",
        ),
        0x02FC => (
            "wrath_protocol::world::messages::guild::CmsgGuildInfoText",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildInfoText",
        ),
        0x03FD => (
            "wrath_protocol::world::messages::guild::CmsgGuildPermissions",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildPermissionsClient",
        ),
        0x03FF => (
            "wrath_protocol::world::messages::guild::CmsgGuildEventLogQuery",
            "wrath_protocol::world::framing::ClientWorldMessage::GuildEventLogQueryClient",
        ),
        _ => panic!("unexpected SPEC-046 client opcode {opcode:#06X}"),
    }
}

fn server_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x0055 => (
            "wrath_protocol::world::messages::guild::SmsgGuildQueryResponse",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildQueryResponse",
        ),
        0x0083 => (
            "wrath_protocol::world::messages::guild::SmsgGuildInvite",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildInvite",
        ),
        0x0086 => (
            "wrath_protocol::world::messages::guild::SmsgGuildDecline",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildDecline",
        ),
        0x0088 => (
            "wrath_protocol::world::messages::guild::SmsgGuildInfo",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildInfo",
        ),
        0x008A => (
            "wrath_protocol::world::messages::guild::SmsgGuildRoster",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildRoster",
        ),
        0x0092 => (
            "wrath_protocol::world::messages::guild::SmsgGuildEvent",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildEvent",
        ),
        0x0093 => (
            "wrath_protocol::world::messages::guild::SmsgGuildCommandResult",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildCommandResult",
        ),
        0x01F1 => (
            "wrath_protocol::world::messages::guild::SmsgSaveGuildEmblem",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgSaveGuildEmblem",
        ),
        0x03FD => (
            "wrath_protocol::world::messages::guild::SmsgGuildPermissions",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildPermissions",
        ),
        0x03FF => (
            "wrath_protocol::world::messages::guild::SmsgGuildEventLogQuery",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgGuildEventLogQuery",
        ),
        _ => panic!("unexpected SPEC-046 server opcode {opcode:#06X}"),
    }
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0054 => matches!(message, ClientWorldMessage::GuildQuery(_)),
        0x0082 => matches!(message, ClientWorldMessage::GuildInvite(_)),
        0x0084 => matches!(message, ClientWorldMessage::GuildAccept(_)),
        0x0085 => matches!(message, ClientWorldMessage::GuildDecline(_)),
        0x0087 => matches!(message, ClientWorldMessage::GuildInfoRequest(_)),
        0x0089 => matches!(message, ClientWorldMessage::GuildRosterRequest(_)),
        0x008B => matches!(message, ClientWorldMessage::GuildPromote(_)),
        0x008D => matches!(message, ClientWorldMessage::GuildLeave(_)),
        0x008E => matches!(message, ClientWorldMessage::GuildRemove(_)),
        0x008F => matches!(message, ClientWorldMessage::GuildDisband(_)),
        0x0090 => matches!(message, ClientWorldMessage::GuildLeader(_)),
        0x0091 => matches!(message, ClientWorldMessage::GuildMotd(_)),
        0x01F1 => matches!(message, ClientWorldMessage::SaveGuildEmblemClient(_)),
        0x0231 => matches!(message, ClientWorldMessage::GuildRank(_)),
        0x0232 => matches!(message, ClientWorldMessage::GuildAddRank(_)),
        0x0233 => matches!(message, ClientWorldMessage::GuildDelRank(_)),
        0x0234 => matches!(message, ClientWorldMessage::GuildSetPublicNote(_)),
        0x0235 => matches!(message, ClientWorldMessage::GuildSetOfficerNote(_)),
        0x02FC => matches!(message, ClientWorldMessage::GuildInfoText(_)),
        0x03FD => matches!(message, ClientWorldMessage::GuildPermissionsClient(_)),
        0x03FF => matches!(message, ClientWorldMessage::GuildEventLogQueryClient(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0055 => matches!(payload, ServerWorldPayload::SmsgGuildQueryResponse(_)),
        0x0083 => matches!(payload, ServerWorldPayload::SmsgGuildInvite(_)),
        0x0086 => matches!(payload, ServerWorldPayload::SmsgGuildDecline(_)),
        0x0088 => matches!(payload, ServerWorldPayload::SmsgGuildInfo(_)),
        0x008A => matches!(payload, ServerWorldPayload::SmsgGuildRoster(_)),
        0x0092 => matches!(payload, ServerWorldPayload::SmsgGuildEvent(_)),
        0x0093 => matches!(payload, ServerWorldPayload::SmsgGuildCommandResult(_)),
        0x01F1 => matches!(payload, ServerWorldPayload::SmsgSaveGuildEmblem(_)),
        0x03FD => matches!(payload, ServerWorldPayload::SmsgGuildPermissions(_)),
        0x03FF => matches!(payload, ServerWorldPayload::SmsgGuildEventLogQuery(_)),
        _ => false,
    }
}

#[test]
fn every_spec_046_manifest_direction_dispatches_its_owner_fixture() {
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
        if fields.get(6) != Some(&"SPEC-046") {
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
                    panic!("guild fixture decodes as one typed payload");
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
            direction => panic!("unexpected SPEC-046 direction {direction}"),
        }
    }
    assert_eq!((client_count, server_count), (21, 10));
}
