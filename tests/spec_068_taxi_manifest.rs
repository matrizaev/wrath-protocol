//! Manifest-driven SPEC-023 taxi and mount dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const FIXTURES: &str = include_str!("fixtures/spec_023/bodies.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
}

const CASES: [Case; 16] = [
    Case {
        opcode: 0x016E,
        direction: "S2C",
        module: "results",
        payload: "SmsgMountresult",
        variant: "SmsgMountResult",
        fixture_id: "S023-016E-SC-RAW",
    },
    Case {
        opcode: 0x016F,
        direction: "S2C",
        module: "results",
        payload: "SmsgDismountresult",
        variant: "SmsgDismountResult",
        fixture_id: "S023-016F-SC-RAW",
    },
    Case {
        opcode: 0x0171,
        direction: "C2S",
        module: "mount",
        payload: "CmsgMountspecialAnim",
        variant: "MountSpecialAnimation",
        fixture_id: "S023-0171-CS-EMPTY",
    },
    Case {
        opcode: 0x0172,
        direction: "S2C",
        module: "mount",
        payload: "SmsgMountspecialAnim",
        variant: "SmsgMountSpecialAnimation",
        fixture_id: "S023-0172-SC-FULL",
    },
    Case {
        opcode: 0x01A9,
        direction: "S2C",
        module: "nodes",
        payload: "SmsgShowtaxinodes",
        variant: "SmsgShowTaxiNodes",
        fixture_id: "S023-01A9-SC-MENU",
    },
    Case {
        opcode: 0x01AA,
        direction: "C2S",
        module: "queries",
        payload: "CmsgTaxinodeStatusQuery",
        variant: "TaxiNodeStatusQuery",
        fixture_id: "S023-01AA-CS-FULL",
    },
    Case {
        opcode: 0x01AB,
        direction: "S2C",
        module: "nodes",
        payload: "SmsgTaxinodeStatus",
        variant: "SmsgTaxiNodeStatus",
        fixture_id: "S023-01AB-SC-RAW",
    },
    Case {
        opcode: 0x01AC,
        direction: "C2S",
        module: "queries",
        payload: "CmsgTaxiqueryavailablenodes",
        variant: "TaxiAvailableNodesQuery",
        fixture_id: "S023-01AC-CS-FULL",
    },
    Case {
        opcode: 0x01AD,
        direction: "C2S",
        module: "queries",
        payload: "CmsgActivatetaxi",
        variant: "ActivateTaxi",
        fixture_id: "S023-01AD-CS-SINGLE",
    },
    Case {
        opcode: 0x01AE,
        direction: "S2C",
        module: "results",
        payload: "SmsgActivatetaxireply",
        variant: "SmsgActivateTaxiReply",
        fixture_id: "S023-01AE-SC-RAW",
    },
    Case {
        opcode: 0x01AF,
        direction: "S2C",
        module: "mount",
        payload: "SmsgNewTaxiPath",
        variant: "SmsgNewTaxiPath",
        fixture_id: "S023-01AF-SC-EMPTY",
    },
    Case {
        opcode: 0x0312,
        direction: "C2S",
        module: "path",
        payload: "CmsgActivatetaxiexpress",
        variant: "ActivateTaxiExpress",
        fixture_id: "S023-0312-CS-THREE",
    },
    Case {
        opcode: 0x0375,
        direction: "C2S",
        module: "mount",
        payload: "CmsgCancelMountAura",
        variant: "CancelMountAura",
        fixture_id: "S023-0375-CS-EMPTY",
    },
    Case {
        opcode: 0x0389,
        direction: "C2S",
        module: "queries",
        payload: "CmsgSetTaxiBenchmarkMode",
        variant: "SetTaxiBenchmarkMode",
        fixture_id: "S023-0389-CS-RAW",
    },
    Case {
        opcode: 0x03AC,
        direction: "S2C",
        module: "mount",
        payload: "SmsgDismount",
        variant: "SmsgDismount",
        fixture_id: "S023-03AC-SC-SPARSE",
    },
    Case {
        opcode: 0x0493,
        direction: "C2S",
        module: "queries",
        payload: "CmsgEnabletaxi",
        variant: "EnableTaxi",
        fixture_id: "S023-0493-CS-FULL",
    },
];

fn fixture_bytes(fixture_id: &str) -> Vec<u8> {
    let hex = FIXTURES
        .lines()
        .filter_map(|line| line.split_once('|'))
        .find(|(id, _)| *id == fixture_id)
        .expect("manifest fixture ID exists in owner table")
        .1;
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_023_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::taxi::{}::{}",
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
                    && row[6] == "SPEC-023"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-023 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(
            row[9],
            format!("{}@tests/fixtures/spec_023/bodies.tsv", case.fixture_id)
        );

        let bytes = fixture_bytes(case.fixture_id);
        if case.direction == "C2S" {
            let opcode = ClientOpcode::new(u32::from(case.opcode));
            let message = decode_client_body(opcode, &bytes, &limits)
                .expect("manifest client fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest client message encodes"),
                bytes
            );
        } else {
            let opcode = ServerOpcode::new(case.opcode);
            let message = decode_server_body(opcode, &bytes, &limits, &context)
                .expect("manifest server fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest server message encodes"),
                bytes
            );
        }
    }
    assert_eq!(CASES.len(), 16);
}
