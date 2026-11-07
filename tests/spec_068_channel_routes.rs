//! SPEC-068 typed dispatch coverage for SPEC-045 channel and voice messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 27] = [
    (
        0x009A,
        "CMSG_CHANNEL_LIST",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x009C,
        "CMSG_CHANNEL_PASSWORD",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x009D,
        "CMSG_CHANNEL_SET_OWNER",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x009E,
        "CMSG_CHANNEL_OWNER",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x009F,
        "CMSG_CHANNEL_MODERATOR",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A0,
        "CMSG_CHANNEL_UNMODERATOR",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A1,
        "CMSG_CHANNEL_MUTE",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A2,
        "CMSG_CHANNEL_UNMUTE",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A3,
        "CMSG_CHANNEL_INVITE",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A4,
        "CMSG_CHANNEL_KICK",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A5,
        "CMSG_CHANNEL_BAN",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A6,
        "CMSG_CHANNEL_UNBAN",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x00A7,
        "CMSG_CHANNEL_ANNOUNCEMENTS",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03AF,
        "CMSG_VOICE_SESSION_ENABLE",
        include_str!("fixtures/spec_045/voice-session-enable-raw-values.hex"),
    ),
    (
        0x03CC,
        "CMSG_CHANNEL_SILENCE_VOICE",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x03CD,
        "CMSG_CHANNEL_SILENCE_ALL",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x03CE,
        "CMSG_CHANNEL_UNSILENCE_VOICE",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x03CF,
        "CMSG_CHANNEL_UNSILENCE_ALL",
        include_str!("fixtures/spec_045/cstrings-x-y.hex"),
    ),
    (
        0x03D2,
        "CMSG_CHANNEL_DISPLAY_LIST",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03D3,
        "CMSG_SET_ACTIVE_VOICE_CHANNEL",
        include_str!("fixtures/spec_045/active-voice-channel.hex"),
    ),
    (
        0x03D6,
        "CMSG_CHANNEL_VOICE_ON",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03D7,
        "CMSG_CHANNEL_VOICE_OFF",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03DB,
        "CMSG_ADD_VOICE_IGNORE",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03DC,
        "CMSG_DEL_VOICE_IGNORE",
        include_str!("fixtures/spec_045/guid-a.hex"),
    ),
    (
        0x03EF,
        "CMSG_SET_CHANNEL_WATCH",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
    (
        0x03F3,
        "CMSG_CLEAR_CHANNEL_WATCH",
        include_str!("fixtures/spec_045/empty.hex"),
    ),
    (
        0x0410,
        "CMSG_DECLINE_CHANNEL_INVITE",
        include_str!("fixtures/spec_045/cstring-x.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 13] = [
    (
        0x0099,
        "SMSG_CHANNEL_NOTIFY selector 00",
        include_str!("fixtures/spec_045/channel-notify-joined.hex"),
    ),
    (
        0x009B,
        "SMSG_CHANNEL_LIST counted members",
        include_str!("fixtures/spec_045/channel-list-two-members.hex"),
    ),
    (
        0x039E,
        "SMSG_VOICE_SESSION_ROSTER_UPDATE counted remote member",
        include_str!("fixtures/spec_045/voice-session-roster-one-remote.hex"),
    ),
    (
        0x039F,
        "SMSG_VOICE_SESSION_LEAVE",
        include_str!("fixtures/spec_045/guid-a-b.hex"),
    ),
    (
        0x03A2,
        "SMSG_VOICE_SET_TALKER_MUTED",
        include_str!("fixtures/spec_045/guid-a-u8.hex"),
    ),
    (
        0x03B1,
        "SMSG_VOICE_PARENTAL_CONTROLS",
        include_str!("fixtures/spec_045/voice-parental-controls.hex"),
    ),
    (
        0x03D5,
        "SMSG_CHANNEL_MEMBER_COUNT",
        include_str!("fixtures/spec_045/channel-member-count.hex"),
    ),
    (
        0x03DA,
        "SMSG_AVAILABLE_VOICE_CHANNEL",
        include_str!("fixtures/spec_045/available-voice-channel.hex"),
    ),
    (
        0x03E0,
        "SMSG_COMSAT_RECONNECT_TRY",
        include_str!("fixtures/spec_045/empty.hex"),
    ),
    (
        0x03E1,
        "SMSG_COMSAT_DISCONNECT",
        include_str!("fixtures/spec_045/empty.hex"),
    ),
    (
        0x03E2,
        "SMSG_COMSAT_CONNECT_FAIL",
        include_str!("fixtures/spec_045/empty.hex"),
    ),
    (
        0x03E3,
        "SMSG_VOICE_CHAT_STATUS",
        include_str!("fixtures/spec_045/voice-chat-status.hex"),
    ),
    (
        0x03FC,
        "SMSG_VOICESESSION_FULL",
        include_str!("fixtures/spec_045/empty.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-045 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x009A => matches!(message, ClientWorldMessage::ChannelList(_)),
        0x009C => matches!(message, ClientWorldMessage::ChannelPassword(_)),
        0x009D => matches!(message, ClientWorldMessage::ChannelSetOwner(_)),
        0x009E => matches!(message, ClientWorldMessage::ChannelOwner(_)),
        0x009F => matches!(message, ClientWorldMessage::ChannelModerator(_)),
        0x00A0 => matches!(message, ClientWorldMessage::ChannelUnmoderator(_)),
        0x00A1 => matches!(message, ClientWorldMessage::ChannelMute(_)),
        0x00A2 => matches!(message, ClientWorldMessage::ChannelUnmute(_)),
        0x00A3 => matches!(message, ClientWorldMessage::ChannelInvite(_)),
        0x00A4 => matches!(message, ClientWorldMessage::ChannelKick(_)),
        0x00A5 => matches!(message, ClientWorldMessage::ChannelBan(_)),
        0x00A6 => matches!(message, ClientWorldMessage::ChannelUnban(_)),
        0x00A7 => matches!(message, ClientWorldMessage::ChannelAnnouncements(_)),
        0x03AF => matches!(message, ClientWorldMessage::VoiceSessionEnable(_)),
        0x03CC => matches!(message, ClientWorldMessage::ChannelSilenceVoice(_)),
        0x03CD => matches!(message, ClientWorldMessage::ChannelSilenceAll(_)),
        0x03CE => matches!(message, ClientWorldMessage::ChannelUnsilenceVoice(_)),
        0x03CF => matches!(message, ClientWorldMessage::ChannelUnsilenceAll(_)),
        0x03D2 => matches!(message, ClientWorldMessage::ChannelDisplayList(_)),
        0x03D3 => matches!(message, ClientWorldMessage::SetActiveVoiceChannel(_)),
        0x03D6 => matches!(message, ClientWorldMessage::ChannelVoiceOn(_)),
        0x03D7 => matches!(message, ClientWorldMessage::ChannelVoiceOff(_)),
        0x03DB => matches!(message, ClientWorldMessage::AddVoiceIgnore(_)),
        0x03DC => matches!(message, ClientWorldMessage::DeleteVoiceIgnore(_)),
        0x03EF => matches!(message, ClientWorldMessage::SetChannelWatch(_)),
        0x03F3 => matches!(message, ClientWorldMessage::ClearChannelWatch(_)),
        0x0410 => matches!(message, ClientWorldMessage::DeclineChannelInvite(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0099 => matches!(payload, ServerWorldPayload::SmsgChannelNotify(_)),
        0x009B => matches!(payload, ServerWorldPayload::SmsgChannelList(_)),
        0x039E => matches!(payload, ServerWorldPayload::SmsgVoiceSessionRosterUpdate(_)),
        0x039F => matches!(payload, ServerWorldPayload::SmsgVoiceSessionLeave(_)),
        0x03A2 => matches!(payload, ServerWorldPayload::SmsgVoiceSetTalkerMuted(_)),
        0x03B1 => matches!(payload, ServerWorldPayload::SmsgVoiceParentalControls(_)),
        0x03D5 => matches!(payload, ServerWorldPayload::SmsgChannelMemberCount(_)),
        0x03DA => matches!(payload, ServerWorldPayload::SmsgAvailableVoiceChannel(_)),
        0x03E0 => matches!(payload, ServerWorldPayload::SmsgComsatReconnectTry(_)),
        0x03E1 => matches!(payload, ServerWorldPayload::SmsgComsatDisconnect(_)),
        0x03E2 => matches!(payload, ServerWorldPayload::SmsgComsatConnectFail(_)),
        0x03E3 => matches!(payload, ServerWorldPayload::SmsgVoiceChatStatus(_)),
        0x03FC => matches!(payload, ServerWorldPayload::SmsgVoicesessionFull(_)),
        _ => false,
    }
}

#[test]
fn admitted_channel_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_name, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-045 client fixture routes through its owner codec");
        assert!(
            client_variant_matches(raw_opcode, &decoded),
            "{fixture_name}"
        );
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed channel client body re-encodes"),
            body,
            "{fixture_name}"
        );
    }
}

#[test]
fn admitted_channel_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_name, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-045 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("channel fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "{fixture_name}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed channel server body re-encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("channel body ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("channel child exists")),
            "{fixture_name}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
