//! Manifest-driven SPEC-021 monster-movement dispatch witnesses.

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
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
}

const MOVE: &str = "wrath_protocol::world::messages::monster_movement::SmsgMonsterMove";
const TRANSPORT_MOVE: &str =
    "wrath_protocol::world::messages::monster_movement::SmsgMonsterMoveTransport";
const SYNC: &str = "wrath_protocol::world::messages::monster_movement::SmsgFlightSplineSync";
const RATE: &str = "wrath_protocol::world::messages::monster_movement::SplineRate";
const STATE: &str = "wrath_protocol::world::messages::monster_movement::SplineState";
const DONE: &str = "wrath_protocol::world::messages::monster_movement::CmsgMoveSplineDone";

const CASES: [Case; 29] = [
    Case {
        opcode: 0x00DD,
        direction: "S2C",
        payload: MOVE,
        variant: "SmsgMonsterMove",
        fixture_id: "S021-00DD-SC",
        fixture_path: "tests/fixtures/spec_021/stop.hex",
    },
    Case {
        opcode: 0x02AE,
        direction: "S2C",
        payload: TRANSPORT_MOVE,
        variant: "SmsgMonsterMoveTransport",
        fixture_id: "S021-02AE-SC",
        fixture_path: "tests/fixtures/spec_021/transport-stop.hex",
    },
    Case {
        opcode: 0x0388,
        direction: "S2C",
        payload: SYNC,
        variant: "SmsgFlightSplineSync",
        fixture_id: "S021-0388-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x02FE,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x02FF,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0300,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0301,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0302,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0303,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0385,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0386,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x045E,
        direction: "S2C",
        payload: RATE,
        variant: "SplineRate",
        fixture_id: "S021-SPLINE-RATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0304,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0305,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0306,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0307,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0308,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0309,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x030A,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x030B,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x030C,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x030D,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x030E,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x031A,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0422,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x0423,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x04D3,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x04D4,
        direction: "S2C",
        payload: STATE,
        variant: "SplineState",
        fixture_id: "S021-SPLINE-STATE-SC",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
    Case {
        opcode: 0x02C9,
        direction: "C2S",
        payload: DONE,
        variant: "MoveSplineDone",
        fixture_id: "S021-02C9-CS",
        fixture_path: "tests/fixtures/spec_021/dispatch-bodies.tsv",
    },
];

fn fixture_hex(id: &str) -> String {
    match id {
        "S021-00DD-SC" => include_str!("fixtures/spec_021/stop.hex").to_owned(),
        "S021-02AE-SC" => include_str!("fixtures/spec_021/transport-stop.hex").to_owned(),
        _ => include_str!("fixtures/spec_021/dispatch-bodies.tsv")
            .lines()
            .filter_map(|line| line.split_once('|'))
            .find(|(fixture_id, _)| *fixture_id == id)
            .expect("manifest fixture ID exists in SPEC-021 body table")
            .1
            .to_owned(),
    }
}

fn fixture_bytes(id: &str) -> Vec<u8> {
    fixture_hex(id)
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_021_manifest_direction_dispatches_its_owner_fixture() {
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
                    && row[6] == "SPEC-021"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-021 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], case.payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let body = fixture_bytes(case.fixture_id);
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
    assert_eq!(CASES.len(), 29);
}
