//! Manifest-driven SPEC-013 envelope dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    CompressedMoves, CompressedUpdateObject, ServerDecodeContext, WorldDecodeLimits,
};
use wrath_protocol::world::framing::decode_server_body;
use wrath_protocol::world::opcode::ServerOpcode;

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    opcode: u16,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

const CASES: [Case; 3] = [
    Case {
        opcode: 0x01F6,
        payload: "wrath_protocol::world::messages::object_update::SmsgUpdateObject",
        variant: "SmsgCompressedUpdateObject",
        fixture_id: "P013-CU-EMPTY",
        fixture_path: "tests/fixtures/spec_013/compressed-update-empty.hex",
        body: include_str!("fixtures/spec_013/compressed-update-empty.hex"),
    },
    Case {
        opcode: 0x02FB,
        payload: "wrath_protocol::world::envelope::CompressedMoves",
        variant: "SmsgCompressedMoves",
        fixture_id: "P013-CM-GUID-BOUNDARIES",
        fixture_path: "tests/fixtures/spec_013/compressed-moves-packed-guid-boundaries.hex",
        body: include_str!("fixtures/spec_013/compressed-moves-packed-guid-boundaries.hex"),
    },
    Case {
        opcode: 0x051E,
        payload: "wrath_protocol::world::envelope::MultipleMoves",
        variant: "SmsgMultipleMoves",
        fixture_id: "P013-MM-GUID-BOUNDARIES",
        fixture_path: "tests/fixtures/spec_013/multiple-moves-packed-guid-boundaries.hex",
        body: include_str!("fixtures/spec_013/multiple-moves-packed-guid-boundaries.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn empty_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[test]
fn every_spec_013_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(64);
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();

    for case in &CASES {
        let expected_opcode = format!("0x{:04X}", case.opcode);
        let expected_variant = format!(
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{}",
            case.variant
        );
        let matching: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.len() == 10
                    && row[2] == expected_opcode
                    && row[3] == "S2C"
                    && row[6] == "SPEC-013"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-013 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "16");
        assert_eq!(row[4], case.payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
        let opcode = ServerOpcode::new(case.opcode);
        let message = decode_server_body(opcode, &bytes, &limits, &empty_context())
            .expect("manifest server fixture dispatches");
        assert_eq!(message.opcode(), opcode);
        assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
        let encoded = message
            .encode_body(ZlibCompressionLevel::None)
            .expect("manifest server message encodes");

        match case.opcode {
            0x01F6 => {
                let inflated = CompressedUpdateObject::decode_body(&encoded, 64)
                    .expect("prepared compressed update re-decodes");
                assert_eq!(inflated.update_body(), [0, 0, 0, 0]);
            }
            0x02FB => {
                let decoded = CompressedMoves::decode_body(&encoded, 64)
                    .expect("prepared compressed moves re-decode");
                assert_eq!(decoded.moves().len(), 2);
            }
            0x051E => assert_eq!(encoded, bytes),
            _ => unreachable!("manifest case opcode is fixed above"),
        }
    }
    assert_eq!(CASES.len(), 3);
}
