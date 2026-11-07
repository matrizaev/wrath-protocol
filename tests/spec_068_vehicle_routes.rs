//! SPEC-068 dispatch coverage for admitted SPEC-024 vehicle bodies.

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
    reason = "checked-in independent SPEC-024 hexadecimal fixtures are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn all_eight_client_vehicle_directions_route_independent_owner_fixtures() {
    let cases = [
        (0x046D, "dismiss-min.hex", "dismiss-min.hex"),
        (0x046D, "dismiss-full.hex", "dismiss-full.hex"),
        (0x0476, "request-exit-empty.hex", "request-exit-empty.hex"),
        (
            0x0477,
            "request-prev-seat-empty.hex",
            "request-prev-seat-empty.hex",
        ),
        (
            0x0478,
            "request-next-seat-empty.hex",
            "request-next-seat-empty.hex",
        ),
        (0x0479, "switch-high.hex", "switch-high.hex"),
        (0x0479, "switch-zero.hex", "switch-zero.hex"),
        (0x0479, "switch-full.hex", "switch-full.hex"),
        (0x0479, "switch-noncanonical.hex", "switch-canonical.hex"),
        (0x049B, "vehicle-change-min.hex", "vehicle-change-min.hex"),
        (0x049B, "vehicle-change-full.hex", "vehicle-change-full.hex"),
        (0x04A8, "player-enter.hex", "player-enter.hex"),
        (0x04A9, "eject-passenger.hex", "eject-passenger.hex"),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, input_fixture, output_fixture) in cases {
        let body = fixture_bytes(input_fixture);
        let expected = fixture_bytes(output_fixture);
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-024 client body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "{input_fixture}");
        match raw_opcode {
            0x046D => assert!(matches!(
                decoded,
                ClientWorldMessage::DismissControlledVehicle(_)
            )),
            0x0476 => assert!(matches!(decoded, ClientWorldMessage::RequestVehicleExit(_))),
            0x0477 => assert!(matches!(
                decoded,
                ClientWorldMessage::RequestVehiclePrevSeat(_)
            )),
            0x0478 => assert!(matches!(
                decoded,
                ClientWorldMessage::RequestVehicleNextSeat(_)
            )),
            0x0479 => assert!(matches!(
                decoded,
                ClientWorldMessage::RequestVehicleSwitchSeat(_)
            )),
            0x049B => assert!(matches!(
                decoded,
                ClientWorldMessage::ChangeSeatsOnControlledVehicle(_)
            )),
            0x04A8 => assert!(matches!(decoded, ClientWorldMessage::PlayerVehicleEnter(_))),
            0x04A9 => assert!(matches!(
                decoded,
                ClientWorldMessage::ControllerEjectPassenger(_)
            )),
            _ => panic!("fixture opcode is an admitted SPEC-024 client direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed vehicle request encodes"),
            expected,
            "{input_fixture}"
        );
    }
}

#[expect(
    clippy::panic,
    reason = "unknown fixture name indicates a test-table defect"
)]
fn fixture_bytes(name: &str) -> Vec<u8> {
    match name {
        "dismiss-min.hex" => hex_bytes(include_str!("fixtures/spec_024/dismiss-min.hex")),
        "dismiss-full.hex" => hex_bytes(include_str!("fixtures/spec_024/dismiss-full.hex")),
        "request-exit-empty.hex" => {
            hex_bytes(include_str!("fixtures/spec_024/request-exit-empty.hex"))
        }
        "request-prev-seat-empty.hex" => hex_bytes(include_str!(
            "fixtures/spec_024/request-prev-seat-empty.hex"
        )),
        "request-next-seat-empty.hex" => hex_bytes(include_str!(
            "fixtures/spec_024/request-next-seat-empty.hex"
        )),
        "switch-high.hex" => hex_bytes(include_str!("fixtures/spec_024/switch-high.hex")),
        "switch-zero.hex" => hex_bytes(include_str!("fixtures/spec_024/switch-zero.hex")),
        "switch-full.hex" => hex_bytes(include_str!("fixtures/spec_024/switch-full.hex")),
        "switch-noncanonical.hex" => {
            hex_bytes(include_str!("fixtures/spec_024/switch-noncanonical.hex"))
        }
        "switch-canonical.hex" => hex_bytes(include_str!("fixtures/spec_024/switch-canonical.hex")),
        "vehicle-change-min.hex" => {
            hex_bytes(include_str!("fixtures/spec_024/vehicle-change-min.hex"))
        }
        "vehicle-change-full.hex" => {
            hex_bytes(include_str!("fixtures/spec_024/vehicle-change-full.hex"))
        }
        "player-enter.hex" => hex_bytes(include_str!("fixtures/spec_024/player-enter.hex")),
        "eject-passenger.hex" => hex_bytes(include_str!("fixtures/spec_024/eject-passenger.hex")),
        _ => panic!("fixture name is listed in the SPEC-024 route table"),
    }
}

#[test]
fn both_server_vehicle_directions_route_and_leave_logout_sibling() {
    let cases = [
        (0x049D, "cancel-aura-empty.hex"),
        (0x04A7, "player-data-zero.hex"),
        (0x04A7, "player-data-full.hex"),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, fixture_name) in cases {
        let body = match fixture_name {
            "cancel-aura-empty.hex" => {
                hex_bytes(include_str!("fixtures/spec_024/cancel-aura-empty.hex"))
            }
            "player-data-zero.hex" => {
                hex_bytes(include_str!("fixtures/spec_024/player-data-zero.hex"))
            }
            _ => hex_bytes(include_str!("fixtures/spec_024/player-data-full.hex")),
        };
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-024 server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-024 body decodes as typed server payload");
        };
        match raw_opcode {
            0x049D => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgOnCancelExpectedRideVehicleAura(_)
            )),
            0x04A7 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgPlayerVehicleData(_)
            )),
            _ => panic!("fixture opcode is an admitted SPEC-024 server direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed vehicle notification encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("vehicle body parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_spec024_vehicle_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x046D, 0x0476, 0x0477, 0x0478, 0x0479, 0x049B, 0x04A8, 0x04A9] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x049D, 0x04A7] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
