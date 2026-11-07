//! SPEC-068 typed dispatch coverage for SPEC-043 social messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str); 13] = [
    (0x0062, "S043-0062-CMSG-WHO"),
    (0x0062, "S043-0062-CMSG-WHO-MAX-FILTERS"),
    (0x0064, "S043-0064-CMSG-WHOIS"),
    (0x0066, "S043-0066-CMSG-CONTACT-LIST"),
    (0x0069, "S043-0069-CMSG-ADD-FRIEND"),
    (0x006A, "S043-006a-CMSG-DEL-FRIEND"),
    (0x006B, "S043-006b-CMSG-SET-CONTACT-NOTES"),
    (0x006C, "S043-006c-CMSG-ADD-IGNORE"),
    (0x006D, "S043-006d-CMSG-DEL-IGNORE"),
    (0x0101, "S043-0101-CS-STANDSTATECHANGE-U32"),
    (0x01CC, "S043-01cc-CMSG-PLAYED-TIME"),
    (0x0374, "S043-0374-CMSG-SET-TITLE"),
    (0x0419, "S043-0419-CMSG-DECLINED-NAMES"),
];

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");

const SERVER_FIXTURES: [(u16, &str); 17] = [
    (0x0063, "S043-0063-SMSG-WHO"),
    (0x0065, "S043-0065-SMSG-WHOIS"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-ONLINE"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-ADDED-ONLINE"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-ADDED-OFFLINE"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-UPDATED-FLAGS"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-UPDATED-AREA"),
    (0x0068, "S043-0068-SMSG-FRIEND-STATUS-UNKNOWN"),
    (0x01CD, "S043-01cd-SMSG-PLAYED-TIME"),
    (0x01FE, "S043-01fe-SMSG-RWHOIS-FAILURE"),
    (0x01FE, "S043-01fe-SMSG-RWHOIS-NOT-FOUND"),
    (0x01FE, "S043-01fe-SMSG-RWHOIS-ACCOUNTS"),
    (0x029D, "S043-029D-SC-STANDSTATE-UPDATE-U8"),
    (0x031C, "S043-031c-SMSG-INVALIDATE-PLAYER"),
    (0x0373, "S043-0373-SMSG-TITLE-EARNED"),
    (0x03C1, "S043-03c1-SMSG-CROSSED-INEBRIATION"),
    (0x03C9, "S043-03c9-SMSG-FEATURE-STATUS"),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-043 fixture literals are valid and named"
)]
fn fixture(id: &str) -> Vec<u8> {
    let line = include_str!("fixtures/spec_043/social-codecs.hex")
        .lines()
        .find(|line| line.starts_with(id))
        .expect("fixture ID exists in SPEC-043 fixture file");
    let (_, body) = line
        .split_once(": ")
        .expect("fixture line separates ID and body bytes");
    body.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0062 => matches!(message, ClientWorldMessage::Who(_)),
        0x0064 => matches!(message, ClientWorldMessage::Whois(_)),
        0x0066 => matches!(message, ClientWorldMessage::ContactList(_)),
        0x0069 => matches!(message, ClientWorldMessage::AddFriend(_)),
        0x006A => matches!(message, ClientWorldMessage::DeleteFriend(_)),
        0x006B => matches!(message, ClientWorldMessage::SetContactNotes(_)),
        0x006C => matches!(message, ClientWorldMessage::AddIgnore(_)),
        0x006D => matches!(message, ClientWorldMessage::DeleteIgnore(_)),
        0x0101 => matches!(message, ClientWorldMessage::StandStateChange(_)),
        0x01CC => matches!(message, ClientWorldMessage::PlayedTime(_)),
        0x0374 => matches!(message, ClientWorldMessage::SetTitle(_)),
        0x0419 => matches!(message, ClientWorldMessage::SetPlayerDeclinedNames(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0063 => matches!(payload, ServerWorldPayload::SmsgWho(_)),
        0x0065 => matches!(payload, ServerWorldPayload::SmsgWhois(_)),
        0x0067 => matches!(payload, ServerWorldPayload::SmsgContactList(_)),
        0x0068 => matches!(payload, ServerWorldPayload::SmsgFriendStatus(_)),
        0x01CD => matches!(payload, ServerWorldPayload::SmsgPlayedTime(_)),
        0x01FE => matches!(payload, ServerWorldPayload::SmsgRWhois(_)),
        0x029D => matches!(payload, ServerWorldPayload::SmsgStandStateUpdate(_)),
        0x031C => matches!(payload, ServerWorldPayload::SmsgInvalidatePlayer(_)),
        0x0373 => matches!(payload, ServerWorldPayload::SmsgTitleEarned(_)),
        0x03C1 => matches!(
            payload,
            ServerWorldPayload::SmsgCrossedInebriationThreshold(_)
        ),
        0x03C9 => matches!(payload, ServerWorldPayload::SmsgFeatureSystemStatus(_)),
        0x041A => matches!(
            payload,
            ServerWorldPayload::SmsgSetPlayerDeclinedNamesResult(_)
        ),
        _ => false,
    }
}

#[test]
fn every_spec_043_manifest_direction_routes_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let rows = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields.get(6) == Some(&"SPEC-043")).then_some(fields)
        });

    let mut count = 0;
    for fields in rows {
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        let (width, dispatch_prefix) = match fields[3] {
            "C2S" => ("32", "wrath_protocol::world::framing::ClientWorldMessage"),
            "S2C" => (
                "16",
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload",
            ),
            direction => panic!("unexpected SPEC-043 direction {direction}"),
        };
        assert_eq!(fields[1], width);
        assert!(fields[4].starts_with("wrath_protocol::world::messages::social::"));
        assert!(fields[5].starts_with(&format!("{dispatch_prefix}::")));
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let variant = fields[5]
            .rsplit("::")
            .next()
            .expect("variant path is nonempty");
        assert_eq!(fields[5], format!("{dispatch_prefix}::{variant}"));
        let opcode_value = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let (fixture_id, path) = fields[9]
            .split_once('@')
            .expect("fixture reference has id and path");
        assert_ne!(fixture_id, "");
        assert_eq!(path, "tests/fixtures/spec_043/social-codecs.hex");
        let body = fixture(fixture_id);
        let debug = match fields[3] {
            "C2S" => {
                let opcode = ClientOpcode::new(opcode_value);
                let message = decode_client_body(opcode, &body, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                assert!(client_variant_matches(opcode_value, &message));
                let debug = format!("{message:?}");
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest client message encodes"),
                    body
                );
                debug
            }
            "S2C" => {
                let opcode = ServerOpcode::new(
                    u16::try_from(opcode_value).expect("manifest server opcode fits u16"),
                );
                let message = decode_server_body(opcode, &body, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let ServerWorldMessage::Payload(payload) = &message else {
                    panic!("social fixture decodes as one typed payload");
                };
                assert!(server_variant_matches(opcode.value(), payload));
                let debug = format!("{message:?}");
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest server message encodes"),
                    body
                );
                debug
            }
            direction => panic!("unexpected SPEC-043 direction {direction}"),
        };
        assert!(debug.contains(&format!("{variant}(")), "{debug}");
        count += 1;
    }
    assert_eq!(count, 24);
}

#[test]
fn admitted_social_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_id) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(fixture_id);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-043 client fixture routes through its owner codec");
        assert!(client_variant_matches(raw_opcode, &decoded));
        assert_eq!(decoded.opcode(), opcode, "fixture {fixture_id}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed social client body re-encodes"),
            body,
            "fixture {fixture_id}"
        );
    }
}

#[test]
fn admitted_social_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_id) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(fixture_id);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-043 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "fixture {fixture_id}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("social fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "fixture {fixture_id}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed social server body re-encodes"),
            body,
            "fixture {fixture_id}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("social body ends at its owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "fixture {fixture_id}");
        assert!(server_variant_matches(
            raw_opcode,
            sequence.first().expect("social child exists")
        ));
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
