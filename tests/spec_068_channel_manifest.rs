//! Manifest-driven SPEC-045 public-dispatch witnesses.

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

fn fixture_body(path: &str) -> &'static str {
    match path {
        "tests/fixtures/spec_045/cstring-x.hex" => {
            include_str!("fixtures/spec_045/cstring-x.hex")
        }
        "tests/fixtures/spec_045/cstrings-x-y.hex" => {
            include_str!("fixtures/spec_045/cstrings-x-y.hex")
        }
        "tests/fixtures/spec_045/voice-session-enable-raw-values.hex" => {
            include_str!("fixtures/spec_045/voice-session-enable-raw-values.hex")
        }
        "tests/fixtures/spec_045/active-voice-channel.hex" => {
            include_str!("fixtures/spec_045/active-voice-channel.hex")
        }
        "tests/fixtures/spec_045/guid-a.hex" => include_str!("fixtures/spec_045/guid-a.hex"),
        "tests/fixtures/spec_045/empty.hex" => include_str!("fixtures/spec_045/empty.hex"),
        "tests/fixtures/spec_045/channel-notify-joined.hex" => {
            include_str!("fixtures/spec_045/channel-notify-joined.hex")
        }
        "tests/fixtures/spec_045/channel-list-two-members.hex" => {
            include_str!("fixtures/spec_045/channel-list-two-members.hex")
        }
        "tests/fixtures/spec_045/voice-session-roster-one-remote.hex" => {
            include_str!("fixtures/spec_045/voice-session-roster-one-remote.hex")
        }
        "tests/fixtures/spec_045/guid-a-b.hex" => {
            include_str!("fixtures/spec_045/guid-a-b.hex")
        }
        "tests/fixtures/spec_045/guid-a-u8.hex" => {
            include_str!("fixtures/spec_045/guid-a-u8.hex")
        }
        "tests/fixtures/spec_045/voice-parental-controls.hex" => {
            include_str!("fixtures/spec_045/voice-parental-controls.hex")
        }
        "tests/fixtures/spec_045/channel-member-count.hex" => {
            include_str!("fixtures/spec_045/channel-member-count.hex")
        }
        "tests/fixtures/spec_045/available-voice-channel.hex" => {
            include_str!("fixtures/spec_045/available-voice-channel.hex")
        }
        "tests/fixtures/spec_045/voice-chat-status.hex" => {
            include_str!("fixtures/spec_045/voice-chat-status.hex")
        }
        _ => panic!("unrecognized SPEC-045 fixture path {path}"),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one explicit match maps every SPEC-045 client direction to its manifest witness"
)]
fn client_descriptor(opcode: u32) -> (&'static str, &'static str, &'static str, &'static str) {
    match opcode {
        0x009A => (
            "CmsgChannelList",
            "ChannelList",
            "S045-009A-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x009C => (
            "CmsgChannelPassword",
            "ChannelPassword",
            "S045-009C-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x009D => (
            "CmsgChannelSetOwner",
            "ChannelSetOwner",
            "S045-009D-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x009E => (
            "CmsgChannelOwner",
            "ChannelOwner",
            "S045-009E-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x009F => (
            "CmsgChannelModerator",
            "ChannelModerator",
            "S045-009F-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A0 => (
            "CmsgChannelUnmoderator",
            "ChannelUnmoderator",
            "S045-00A0-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A1 => (
            "CmsgChannelMute",
            "ChannelMute",
            "S045-00A1-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A2 => (
            "CmsgChannelUnmute",
            "ChannelUnmute",
            "S045-00A2-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A3 => (
            "CmsgChannelInvite",
            "ChannelInvite",
            "S045-00A3-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A4 => (
            "CmsgChannelKick",
            "ChannelKick",
            "S045-00A4-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A5 => (
            "CmsgChannelBan",
            "ChannelBan",
            "S045-00A5-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A6 => (
            "CmsgChannelUnban",
            "ChannelUnban",
            "S045-00A6-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x00A7 => (
            "CmsgChannelAnnouncements",
            "ChannelAnnouncements",
            "S045-00A7-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03AF => (
            "CmsgVoiceSessionEnable",
            "VoiceSessionEnable",
            "S045-03AF-CS-RAW-VOICE-ENABLE-OCTETS-READ",
            "voice-session-enable-raw-values.hex",
        ),
        0x03CC => (
            "CmsgChannelSilenceVoice",
            "ChannelSilenceVoice",
            "S045-03CC-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x03CD => (
            "CmsgChannelSilenceAll",
            "ChannelSilenceAll",
            "S045-03CD-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x03CE => (
            "CmsgChannelUnsilenceVoice",
            "ChannelUnsilenceVoice",
            "S045-03CE-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x03CF => (
            "CmsgChannelUnsilenceAll",
            "ChannelUnsilenceAll",
            "S045-03CF-CS-TWO-CSTRINGS-READ",
            "cstrings-x-y.hex",
        ),
        0x03D2 => (
            "CmsgChannelDisplayList",
            "ChannelDisplayList",
            "S045-03D2-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03D3 => (
            "CmsgSetActiveVoiceChannel",
            "SetActiveVoiceChannel",
            "S045-03D3-CS-SESSION-TYPE-AND-NAME-READ",
            "active-voice-channel.hex",
        ),
        0x03D6 => (
            "CmsgChannelVoiceOn",
            "ChannelVoiceOn",
            "S045-03D6-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03D7 => (
            "CmsgChannelVoiceOff",
            "ChannelVoiceOff",
            "S045-03D7-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03DB => (
            "CmsgAddVoiceIgnore",
            "AddVoiceIgnore",
            "S045-03DB-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03DC => (
            "CmsgDelVoiceIgnore",
            "DeleteVoiceIgnore",
            "S045-03DC-CS-GUID-READ",
            "guid-a.hex",
        ),
        0x03EF => (
            "CmsgSetChannelWatch",
            "SetChannelWatch",
            "S045-03EF-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        0x03F3 => (
            "CmsgClearChannelWatch",
            "ClearChannelWatch",
            "S045-03F3-CS-EMPTY-READ",
            "empty.hex",
        ),
        0x0410 => (
            "CmsgDeclineChannelInvite",
            "DeclineChannelInvite",
            "S045-0410-CS-ONE-CSTRING-READ",
            "cstring-x.hex",
        ),
        _ => panic!("unexpected SPEC-045 client opcode {opcode:#06X}"),
    }
}

fn server_descriptor(opcode: u16) -> (&'static str, &'static str, &'static str, &'static str) {
    match opcode {
        0x0099 => (
            "SmsgChannelNotify",
            "SmsgChannelNotify",
            "S045-0099-SC-SEL-00-READ",
            "channel-notify-joined.hex",
        ),
        0x009B => (
            "SmsgChannelList",
            "SmsgChannelList",
            "S045-009B-SC-DISPLAY-REGULAR-TWO-MEMBERS-READ",
            "channel-list-two-members.hex",
        ),
        0x039E => (
            "SmsgVoiceSessionRosterUpdate",
            "SmsgVoiceSessionRosterUpdate",
            "S045-039E-SC-ROSTER-ONE-REMOTE-READ",
            "voice-session-roster-one-remote.hex",
        ),
        0x039F => (
            "SmsgVoiceSessionLeave",
            "SmsgVoiceSessionLeave",
            "S045-039F-SC-TWO-GUIDS-READ",
            "guid-a-b.hex",
        ),
        0x03A2 => (
            "SmsgVoiceSetTalkerMuted",
            "SmsgVoiceSetTalkerMuted",
            "S045-03A2-SC-GUID-AND-RAW-OCTET-READ",
            "guid-a-u8.hex",
        ),
        0x03B1 => (
            "SmsgVoiceParentalControls",
            "SmsgVoiceParentalControls",
            "S045-03B1-SC-RAW-PARENTAL-CONTROLS-READ",
            "voice-parental-controls.hex",
        ),
        0x03D5 => (
            "SmsgChannelMemberCount",
            "SmsgChannelMemberCount",
            "S045-03D5-SC-RAW-COUNT-AND-FLAGS-READ",
            "channel-member-count.hex",
        ),
        0x03DA => (
            "SmsgAvailableVoiceChannel",
            "SmsgAvailableVoiceChannel",
            "S045-03DA-SC-SESSION-TYPE-NAME-PLAYER-READ",
            "available-voice-channel.hex",
        ),
        0x03E0 => (
            "SmsgComsatReconnectTry",
            "SmsgComsatReconnectTry",
            "S045-03E0-SC-EMPTY-READ",
            "empty.hex",
        ),
        0x03E1 => (
            "SmsgComsatDisconnect",
            "SmsgComsatDisconnect",
            "S045-03E1-SC-EMPTY-READ",
            "empty.hex",
        ),
        0x03E2 => (
            "SmsgComsatConnectFail",
            "SmsgComsatConnectFail",
            "S045-03E2-SC-EMPTY-READ",
            "empty.hex",
        ),
        0x03E3 => (
            "SmsgVoiceChatStatus",
            "SmsgVoiceChatStatus",
            "S045-03E3-SC-RAW-STATUS-READ",
            "voice-chat-status.hex",
        ),
        0x03FC => (
            "SmsgVoicesessionFull",
            "SmsgVoicesessionFull",
            "S045-03FC-SC-EMPTY-READ",
            "empty.hex",
        ),
        _ => panic!("unexpected SPEC-045 server opcode {opcode:#06X}"),
    }
}

#[expect(
    clippy::expect_used,
    reason = "checked-in fixture octets are hexadecimal"
)]
fn parse_fixture(path: &str) -> Vec<u8> {
    fixture_body(path)
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_045_manifest_direction_dispatches_its_owner_fixture() {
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
        if fields.get(6) != Some(&"SPEC-045") {
            continue;
        }
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let opcode_value = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let refs: Vec<&str> = fields[9].split(';').collect();
        assert_eq!(refs.len(), 1);
        let (fixture_id, fixture_path) = refs[0]
            .split_once('@')
            .expect("manifest fixture ref has ID and path");

        match fields[3] {
            "C2S" => {
                assert_eq!(fields[1], "32");
                let (payload, variant, expected_fixture_id, suffix) =
                    client_descriptor(opcode_value);
                let payload_type = format!("wrath_protocol::world::messages::channel::{payload}");
                let dispatch_variant =
                    format!("wrath_protocol::world::framing::ClientWorldMessage::{variant}");
                let expected_path = format!("tests/fixtures/spec_045/{suffix}");
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                assert_eq!(fixture_id, expected_fixture_id);
                assert_eq!(fixture_path, expected_path);
                let body = parse_fixture(fixture_path);
                let opcode = ClientOpcode::new(opcode_value);
                let message = decode_client_body(opcode, &body, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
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
                let (payload, variant, expected_fixture_id, suffix) =
                    server_descriptor(opcode_value);
                let payload_type = format!("wrath_protocol::world::messages::channel::{payload}");
                let dispatch_variant = format!(
                    "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant}"
                );
                let expected_path = format!("tests/fixtures/spec_045/{suffix}");
                assert_eq!(fields[4], payload_type);
                assert_eq!(fields[5], dispatch_variant);
                assert_eq!(fixture_id, expected_fixture_id);
                assert_eq!(fixture_path, expected_path);
                let body = parse_fixture(fixture_path);
                let opcode = ServerOpcode::new(opcode_value);
                let message = decode_server_body(opcode, &body, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let ServerWorldMessage::Payload(payload) = &message else {
                    panic!("channel fixture decodes as one typed payload");
                };
                assert!(format!("{payload:?}").contains(&format!("{variant}(")));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest server message encodes"),
                    body
                );
                server_count += 1;
            }
            direction => panic!("unexpected SPEC-045 direction {direction}"),
        }
    }
    assert_eq!((client_count, server_count), (27, 13));
}
