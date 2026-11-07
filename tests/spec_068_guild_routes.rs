//! SPEC-068 typed dispatch coverage for SPEC-046 guild messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 21] = [
    (
        0x0054,
        "CMSG_GUILD_QUERY",
        include_str!("fixtures/spec_046/cmsg-guild-query.hex"),
    ),
    (
        0x0082,
        "CMSG_GUILD_INVITE",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x0084,
        "CMSG_GUILD_ACCEPT",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x0085,
        "CMSG_GUILD_DECLINE",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x0087,
        "CMSG_GUILD_INFO",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x0089,
        "CMSG_GUILD_ROSTER",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x008B,
        "CMSG_GUILD_PROMOTE",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x008D,
        "CMSG_GUILD_LEAVE",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x008E,
        "CMSG_GUILD_REMOVE",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x008F,
        "CMSG_GUILD_DISBAND",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x0090,
        "CMSG_GUILD_LEADER",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x0091,
        "CMSG_GUILD_MOTD",
        include_str!("fixtures/spec_046/cmsg-motd.hex"),
    ),
    (
        0x01F1,
        "MSG_SAVE_GUILD_EMBLEM C→S",
        include_str!("fixtures/spec_046/msg-save-guild-emblem-client.hex"),
    ),
    (
        0x0231,
        "CMSG_GUILD_RANK",
        include_str!("fixtures/spec_046/cmsg-guild-rank.hex"),
    ),
    (
        0x0232,
        "CMSG_GUILD_ADD_RANK",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x0233,
        "CMSG_GUILD_DEL_RANK",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x0234,
        "CMSG_GUILD_SET_PUBLIC_NOTE",
        include_str!("fixtures/spec_046/cmsg-public-note.hex"),
    ),
    (
        0x0235,
        "CMSG_GUILD_SET_OFFICER_NOTE",
        include_str!("fixtures/spec_046/cmsg-officer-note.hex"),
    ),
    (
        0x02FC,
        "CMSG_GUILD_INFO_TEXT",
        include_str!("fixtures/spec_046/cmsg-info-text.hex"),
    ),
    (
        0x03FD,
        "MSG_GUILD_PERMISSIONS C→S",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
    (
        0x03FF,
        "MSG_GUILD_EVENT_LOG_QUERY C→S",
        include_str!("fixtures/spec_046/empty.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 16] = [
    (
        0x0055,
        "SMSG_GUILD_QUERY_RESPONSE",
        include_str!("fixtures/spec_046/smsg-guild-query-response.hex"),
    ),
    (
        0x0083,
        "SMSG_GUILD_INVITE",
        include_str!("fixtures/spec_046/smsg-guild-invite.hex"),
    ),
    (
        0x0086,
        "SMSG_GUILD_DECLINE",
        include_str!("fixtures/spec_046/cstring-x.hex"),
    ),
    (
        0x0088,
        "SMSG_GUILD_INFO",
        include_str!("fixtures/spec_046/smsg-guild-info.hex"),
    ),
    (
        0x008A,
        "SMSG_GUILD_ROSTER mixed offline/online",
        include_str!("fixtures/spec_046/smsg-guild-roster-mixed.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT unknown selector with maximum descriptions",
        include_str!("fixtures/spec_046/smsg-guild-event-promotion.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT joined GUID tail",
        include_str!("fixtures/spec_046/smsg-guild-event-joined.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT left GUID tail",
        include_str!("fixtures/spec_046/smsg-guild-event-left.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT signed-on GUID tail",
        include_str!("fixtures/spec_046/smsg-guild-event-signed-on.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT signed-off GUID tail",
        include_str!("fixtures/spec_046/smsg-guild-event-signed-off.hex"),
    ),
    (
        0x0092,
        "SMSG_GUILD_EVENT unknown empty",
        include_str!("fixtures/spec_046/smsg-guild-event-unknown-empty.hex"),
    ),
    (
        0x0093,
        "SMSG_GUILD_COMMAND_RESULT",
        include_str!("fixtures/spec_046/smsg-guild-command-result.hex"),
    ),
    (
        0x01F1,
        "MSG_SAVE_GUILD_EMBLEM S→C",
        include_str!("fixtures/spec_046/msg-save-guild-emblem-server.hex"),
    ),
    (
        0x03FD,
        "MSG_GUILD_PERMISSIONS S→C",
        include_str!("fixtures/spec_046/msg-guild-permissions-server.hex"),
    ),
    (
        0x03FF,
        "MSG_GUILD_EVENT_LOG_QUERY empty response",
        include_str!("fixtures/spec_046/msg-guild-event-log-empty.hex"),
    ),
    (
        0x03FF,
        "MSG_GUILD_EVENT_LOG_QUERY selector branches",
        include_str!("fixtures/spec_046/msg-guild-event-log-server.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-046 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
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
fn admitted_guild_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_name, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-046 client fixture routes through its owner codec");
        assert!(
            client_variant_matches(raw_opcode, &decoded),
            "{fixture_name}"
        );
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed guild client body re-encodes"),
            body,
            "{fixture_name}"
        );
    }
}

#[test]
fn admitted_guild_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_name, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-046 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("guild fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "{fixture_name}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed guild server body re-encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("guild body ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("guild child exists")),
            "{fixture_name}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
