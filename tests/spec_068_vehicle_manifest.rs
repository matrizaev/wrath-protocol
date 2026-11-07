//! Manifest-driven SPEC-024 vehicle dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_file: &'static str,
    body: &'static str,
}

const CASES: [Case; 10] = [
    Case {
        opcode: 0x046D,
        direction: "C2S",
        module: "dismiss_controlled",
        payload: "CmsgDismissControlledVehicle",
        variant: "DismissControlledVehicle",
        fixture_id: "S024-046D-CS-MIN",
        fixture_file: "dismiss-min.hex",
        body: include_str!("fixtures/spec_024/dismiss-min.hex"),
    },
    Case {
        opcode: 0x0476,
        direction: "C2S",
        module: "request_exit",
        payload: "CmsgRequestVehicleExit",
        variant: "RequestVehicleExit",
        fixture_id: "S024-0476-CS-EMPTY",
        fixture_file: "request-exit-empty.hex",
        body: include_str!("fixtures/spec_024/request-exit-empty.hex"),
    },
    Case {
        opcode: 0x0477,
        direction: "C2S",
        module: "request_prev_seat",
        payload: "CmsgRequestVehiclePrevSeat",
        variant: "RequestVehiclePrevSeat",
        fixture_id: "S024-0477-CS-EMPTY",
        fixture_file: "request-prev-seat-empty.hex",
        body: include_str!("fixtures/spec_024/request-prev-seat-empty.hex"),
    },
    Case {
        opcode: 0x0478,
        direction: "C2S",
        module: "request_next_seat",
        payload: "CmsgRequestVehicleNextSeat",
        variant: "RequestVehicleNextSeat",
        fixture_id: "S024-0478-CS-EMPTY",
        fixture_file: "request-next-seat-empty.hex",
        body: include_str!("fixtures/spec_024/request-next-seat-empty.hex"),
    },
    Case {
        opcode: 0x0479,
        direction: "C2S",
        module: "switch_seat",
        payload: "CmsgRequestVehicleSwitchSeat",
        variant: "RequestVehicleSwitchSeat",
        fixture_id: "S024-0479-CS-HIGH",
        fixture_file: "switch-high.hex",
        body: include_str!("fixtures/spec_024/switch-high.hex"),
    },
    Case {
        opcode: 0x049B,
        direction: "C2S",
        module: "change_seats",
        payload: "CmsgChangeSeatsOnControlledVehicle",
        variant: "ChangeSeatsOnControlledVehicle",
        fixture_id: "S024-049B-CS-MIN",
        fixture_file: "vehicle-change-min.hex",
        body: include_str!("fixtures/spec_024/vehicle-change-min.hex"),
    },
    Case {
        opcode: 0x049D,
        direction: "S2C",
        module: "cancel_expected_ride_aura",
        payload: "SmsgOnCancelExpectedRideVehicleAura",
        variant: "SmsgOnCancelExpectedRideVehicleAura",
        fixture_id: "S024-049D-SC-EMPTY",
        fixture_file: "cancel-aura-empty.hex",
        body: include_str!("fixtures/spec_024/cancel-aura-empty.hex"),
    },
    Case {
        opcode: 0x04A7,
        direction: "S2C",
        module: "player_data",
        payload: "SmsgPlayerVehicleData",
        variant: "SmsgPlayerVehicleData",
        fixture_id: "S024-04A7-SC-ZERO",
        fixture_file: "player-data-zero.hex",
        body: include_str!("fixtures/spec_024/player-data-zero.hex"),
    },
    Case {
        opcode: 0x04A8,
        direction: "C2S",
        module: "player_enter",
        payload: "CmsgPlayerVehicleEnter",
        variant: "PlayerVehicleEnter",
        fixture_id: "S024-04A8-CS-FULL",
        fixture_file: "player-enter.hex",
        body: include_str!("fixtures/spec_024/player-enter.hex"),
    },
    Case {
        opcode: 0x04A9,
        direction: "C2S",
        module: "eject_passenger",
        payload: "CmsgControllerEjectPassenger",
        variant: "ControllerEjectPassenger",
        fixture_id: "S024-04A9-CS-FULL",
        fixture_file: "eject-passenger.hex",
        body: include_str!("fixtures/spec_024/eject-passenger.hex"),
    },
];

fn bytes(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_024_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();

    for case in &CASES {
        let expected_opcode = format!("0x{:04X}", case.opcode);
        let expected_payload = format!(
            "wrath_protocol::world::messages::vehicle::{}::{}",
            case.module, case.payload
        );
        let expected_variant = match case.direction {
            "C2S" => format!(
                "wrath_protocol::world::framing::ClientWorldMessage::{}",
                case.variant
            ),
            "S2C" => format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{}",
                case.variant
            ),
            direction => panic!("unexpected direction {direction}"),
        };
        let matching: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.len() == 10
                    && row[2] == expected_opcode
                    && row[3] == case.direction
                    && row[6] == "SPEC-024"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-024 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(
            row[9],
            format!(
                "{}@tests/fixtures/spec_024/{}",
                case.fixture_id, case.fixture_file
            )
        );

        let body = bytes(case.body);
        if case.direction == "C2S" {
            let opcode = ClientOpcode::new(u32::from(case.opcode));
            let message = decode_client_body(opcode, &body, &limits)
                .expect("manifest client fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest client message encodes"),
                body
            );
        } else {
            let opcode = ServerOpcode::new(case.opcode);
            let message = decode_server_body(opcode, &body, &limits, &context)
                .expect("manifest server fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest server message encodes"),
                body
            );
        }
    }
    assert_eq!(CASES.len(), 10);
}
