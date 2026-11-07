//! SPEC-068 typed dispatch coverage for admitted SPEC-027 gameobject bodies.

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

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x00B1 => matches!(message, ClientWorldMessage::GameObjectUse(_)),
        0x00B4 => matches!(message, ClientWorldMessage::AreaTrigger(_)),
        0x0481 => matches!(message, ClientWorldMessage::GameObjectReportUse(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0032 => matches!(
            payload,
            ServerWorldPayload::SmsgDestructibleBuildingDamage(_)
        ),
        0x00B3 => matches!(
            payload,
            ServerWorldPayload::SmsgGameObjectCustomAnimation(_)
        ),
        0x01DF => matches!(payload, ServerWorldPayload::SmsgGameObjectPageText(_)),
        0x0215 => matches!(
            payload,
            ServerWorldPayload::SmsgGameObjectDespawnAnimation(_)
        ),
        0x0278 => matches!(payload, ServerWorldPayload::SmsgPlayObjectSound(_)),
        0x02A7 => matches!(payload, ServerWorldPayload::SmsgGameObjectResetState(_)),
        0x02B8 => matches!(payload, ServerWorldPayload::SmsgAreaTriggerMessage(_)),
        _ => false,
    }
}

#[test]
fn admitted_gameobject_client_directions_route_owner_fixtures() {
    let cases = [
        (
            0x00B1,
            "CMSG_GAMEOBJ_USE",
            hex_bytes(include_str!("fixtures/spec_027/gameobject-use.hex")),
        ),
        (
            0x00B4,
            "CMSG_AREATRIGGER",
            hex_bytes(include_str!("fixtures/spec_027/area-trigger-raw-id.hex")),
        ),
        (
            0x0481,
            "CMSG_GAMEOBJ_REPORT_USE",
            hex_bytes(include_str!("fixtures/spec_027/report-use.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, fixture_id, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-027 client fixture routes through canonical owner");
        assert!(client_variant_matches(raw_opcode, &decoded), "{fixture_id}");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-027 client body encodes"),
            body,
            "{fixture_id}"
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table-driven test validates every server fixture and child-boundary invariant"
)]
fn admitted_gameobject_server_directions_route_and_stop_before_siblings() {
    let cases = [
        (
            0x0032,
            "destructible-damage-min",
            hex_bytes(include_str!(
                "fixtures/spec_027/destructible-damage-min.hex"
            )),
        ),
        (
            0x0032,
            "destructible-damage-mixed-packed",
            hex_bytes(include_str!(
                "fixtures/spec_027/destructible-damage-mixed-packed.hex"
            )),
        ),
        (
            0x0032,
            "destructible-damage-positive-change",
            hex_bytes(include_str!(
                "fixtures/spec_027/destructible-damage-positive-change.hex"
            )),
        ),
        (
            0x0032,
            "destructible-damage-max-packed",
            hex_bytes(include_str!(
                "fixtures/spec_027/destructible-damage-max-packed.hex"
            )),
        ),
        (
            0x00B3,
            "custom-animation-raw-id",
            hex_bytes(include_str!(
                "fixtures/spec_027/custom-animation-raw-id.hex"
            )),
        ),
        (
            0x00B3,
            "custom-animation-zero-id",
            hex_bytes(include_str!(
                "fixtures/spec_027/custom-animation-zero-id.hex"
            )),
        ),
        (
            0x01DF,
            "page-text",
            hex_bytes(include_str!("fixtures/spec_027/page-text.hex")),
        ),
        (
            0x0215,
            "despawn-animation",
            hex_bytes(include_str!("fixtures/spec_027/despawn-animation.hex")),
        ),
        (
            0x0278,
            "play-object-sound",
            hex_bytes(include_str!("fixtures/spec_027/play-object-sound.hex")),
        ),
        (
            0x0278,
            "play-object-sound-zero-id",
            hex_bytes(include_str!(
                "fixtures/spec_027/play-object-sound-zero-id.hex"
            )),
        ),
        (
            0x0278,
            "play-object-sound-max-id",
            hex_bytes(include_str!(
                "fixtures/spec_027/play-object-sound-max-id.hex"
            )),
        ),
        (
            0x02A7,
            "reset-state",
            hex_bytes(include_str!("fixtures/spec_027/reset-state.hex")),
        ),
        (
            0x02B8,
            "area-trigger-message",
            hex_bytes(include_str!("fixtures/spec_027/area-trigger-message.hex")),
        ),
        (
            0x02B8,
            "area-trigger-message-empty",
            hex_bytes(include_str!(
                "fixtures/spec_027/area-trigger-message-empty.hex"
            )),
        ),
        (
            0x02B8,
            "area-trigger-message-raw-bytes",
            hex_bytes(include_str!(
                "fixtures/spec_027/area-trigger-message-raw-bytes.hex"
            )),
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
            .expect("SPEC-027 server fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-027 leaf fixture decodes as one typed payload");
        };
        assert!(server_variant_matches(raw_opcode, payload), "{fixture_id}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-027 server body encodes"),
            body,
            "{fixture_id}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("SPEC-027 shared reader stops at the owner-defined boundary");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_id}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("SPEC-027 child exists")),
            "{fixture_id}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

#[test]
fn noncanonical_destructible_packed_guid_routes_and_reencodes_canonically() {
    let body = hex_bytes(include_str!(
        "fixtures/spec_027/destructible-damage-noncanonical-selected-zero.hex"
    ));
    let canonical = hex_bytes(include_str!(
        "fixtures/spec_027/destructible-damage-min.hex"
    ));
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let decoded = decode_server_body(ServerOpcode::new(0x0032), &body, &limits, &context)
        .expect("selected zero packed octet is accepted by owner codec");

    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("canonical packed GUID encoding succeeds"),
        canonical
    );
}

proptest! {
    #[test]
    fn arbitrary_gameobject_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x00B1, 0x00B4, 0x0481] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_gameobject_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x0032, 0x00B3, 0x01DF, 0x0215, 0x0278, 0x02A7, 0x02B8] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
