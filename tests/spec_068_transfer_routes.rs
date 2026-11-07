//! SPEC-068 typed dispatch coverage for admitted SPEC-022 transfer messages.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "SPEC-022 fixture IDs are checked in and listed in the dossier"
)]
fn table_fixture(id: &str) -> Vec<u8> {
    let literal = include_str!("fixtures/spec_022/bodies.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('|'))
        .find(|(fixture_id, _)| *fixture_id == id)
        .expect("fixture ID exists in SPEC-022 table")
        .1;
    hex_bytes(literal)
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0008 => matches!(message, ClientWorldMessage::WorldTeleport(_)),
        0x0009 => matches!(message, ClientWorldMessage::TeleportToUnit(_)),
        0x00C6 => matches!(message, ClientWorldMessage::MoveTeleportCheat(_)),
        0x00C7 => matches!(message, ClientWorldMessage::MoveTeleportAck(_)),
        0x00DC => matches!(message, ClientWorldMessage::MoveWorldportAck(_)),
        0x01B5 => matches!(message, ClientWorldMessage::BinderActivate(_)),
        0x0370 => matches!(message, ClientWorldMessage::LfgTeleport(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x003E => matches!(payload, ServerWorldPayload::SmsgNewWorld(_)),
        0x0040 => matches!(payload, ServerWorldPayload::SmsgTransferAborted(_)),
        0x00C5 => matches!(payload, ServerWorldPayload::SmsgMoveTeleport(_)),
        0x00C7 => matches!(payload, ServerWorldPayload::SmsgMoveTeleportAck(_)),
        0x0155 => matches!(payload, ServerWorldPayload::SmsgBindpointupdate(_)),
        0x0157 => matches!(payload, ServerWorldPayload::SmsgBindzonereply(_)),
        0x0158 => matches!(payload, ServerWorldPayload::SmsgPlayerbound(_)),
        0x0200 => matches!(payload, ServerWorldPayload::SmsgLfgTeleportDenied(_)),
        0x02EB => matches!(payload, ServerWorldPayload::SmsgBinderConfirm(_)),
        _ => false,
    }
}

#[test]
fn admitted_transfer_client_directions_route_owner_fixtures() {
    let cases = [
        (
            0x0008,
            "WORLD-TELEPORT-NATIVE-WRITER",
            hex_bytes(include_str!(
                "fixtures/spec_022/world-teleport-native-writer.hex"
            )),
        ),
        (0x0009, "S022-0009-CS", table_fixture("S022-0009-CS")),
        (
            0x00C6,
            "S022-00C6-CS-NATIVE-PORT",
            hex_bytes(include_str!("fixtures/spec_022/teleport-cheat-client.hex")),
        ),
        (0x00C7, "S022-00C7-CS", table_fixture("S022-00C7-CS")),
        (0x00DC, "S022-00DC-CS", table_fixture("S022-00DC-CS")),
        (0x01B5, "S022-01B5-CS", table_fixture("S022-01B5-CS")),
        (0x0370, "S022-0370-CS", table_fixture("S022-0370-CS")),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, fixture_id, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-022 client fixture routes through canonical owner");
        assert!(client_variant_matches(raw_opcode, &decoded), "{fixture_id}");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-022 client body encodes"),
            body,
            "{fixture_id}"
        );
    }
}

#[test]
fn admitted_transfer_server_directions_route_and_stop_before_compound_siblings() {
    let cases = [
        (0x003E, "S022-003E-SC", table_fixture("S022-003E-SC")),
        (
            0x0040,
            "S022-0040-SC-PLAIN",
            table_fixture("S022-0040-SC-PLAIN"),
        ),
        (
            0x0040,
            "S022-0040-SC-EXPANSION",
            table_fixture("S022-0040-SC-EXPANSION"),
        ),
        (
            0x0040,
            "S022-0040-SC-DIFFICULTY",
            table_fixture("S022-0040-SC-DIFFICULTY"),
        ),
        (
            0x0040,
            "S022-0040-SC-UNIQUE",
            table_fixture("S022-0040-SC-UNIQUE"),
        ),
        (
            0x00C5,
            "MOVE-TELEPORT-SERVER-TO-CLIENT-BASE",
            hex_bytes(include_str!(
                "fixtures/spec_022/msg-move-teleport-server-to-client.hex"
            )),
        ),
        (0x00C7, "S022-00C7-SC", table_fixture("S022-00C7-SC")),
        (0x0155, "S022-0155-SC", table_fixture("S022-0155-SC")),
        (
            0x0157,
            "S022-0157-SC-TWO-WORDS",
            hex_bytes(include_str!("fixtures/spec_022/bind-zone-reply.hex")),
        ),
        (0x0158, "S022-0158-SC", table_fixture("S022-0158-SC")),
        (0x0200, "S022-0200-SC", table_fixture("S022-0200-SC")),
        (
            0x02EB,
            "S022-02EB-SC-NO-AREA",
            hex_bytes(include_str!("fixtures/spec_022/binder-confirm.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, fixture_id, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-022 server fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-022 leaf fixture decodes as one typed payload");
        };
        assert!(server_variant_matches(raw_opcode, payload), "{fixture_id}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-022 server body encodes"),
            body,
            "{fixture_id}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("SPEC-022 shared reader stops at the owner-defined boundary");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_id}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("SPEC-022 child exists")),
            "{fixture_id}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_transfer_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0008, 0x0009, 0x00C6, 0x00C7, 0x00DC, 0x01B5, 0x0370] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_transfer_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x003E, 0x0040, 0x00C5, 0x00C7, 0x0155, 0x0157, 0x0158, 0x0200, 0x02EB] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
