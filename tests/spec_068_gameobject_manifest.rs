//! Manifest-driven SPEC-027 gameobject dispatch witnesses.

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
    body: &'static str,
}

const CASES: [Case; 10] = [
    Case {
        opcode: 0x0032,
        direction: "S2C",
        payload: "SmsgDestructibleBuildingDamage",
        variant: "SmsgDestructibleBuildingDamage",
        fixture_id: "S027-0032-SC-DAMAGE-MIXED-PACKED-READ",
        fixture_path: "tests/fixtures/spec_027/destructible-damage-mixed-packed.hex",
        body: include_str!("fixtures/spec_027/destructible-damage-mixed-packed.hex"),
    },
    Case {
        opcode: 0x00B1,
        direction: "C2S",
        payload: "CmsgGameObjectUse",
        variant: "GameObjectUse",
        fixture_id: "S027-00B1-CS-USE-HIGH-GUID-READ",
        fixture_path: "tests/fixtures/spec_027/gameobject-use.hex",
        body: include_str!("fixtures/spec_027/gameobject-use.hex"),
    },
    Case {
        opcode: 0x00B3,
        direction: "S2C",
        payload: "SmsgGameObjectCustomAnimation",
        variant: "SmsgGameObjectCustomAnimation",
        fixture_id: "S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-READ",
        fixture_path: "tests/fixtures/spec_027/custom-animation-raw-id.hex",
        body: include_str!("fixtures/spec_027/custom-animation-raw-id.hex"),
    },
    Case {
        opcode: 0x00B4,
        direction: "C2S",
        payload: "CmsgAreaTrigger",
        variant: "AreaTrigger",
        fixture_id: "S027-00B4-CS-TRIGGER-RAW-ID-READ",
        fixture_path: "tests/fixtures/spec_027/area-trigger-raw-id.hex",
        body: include_str!("fixtures/spec_027/area-trigger-raw-id.hex"),
    },
    Case {
        opcode: 0x01DF,
        direction: "S2C",
        payload: "SmsgGameObjectPageText",
        variant: "SmsgGameObjectPageText",
        fixture_id: "S027-01DF-SC-PAGE-GUID-READ",
        fixture_path: "tests/fixtures/spec_027/page-text.hex",
        body: include_str!("fixtures/spec_027/page-text.hex"),
    },
    Case {
        opcode: 0x0215,
        direction: "S2C",
        payload: "SmsgGameObjectDespawnAnimation",
        variant: "SmsgGameObjectDespawnAnimation",
        fixture_id: "S027-0215-SC-DESPAWN-GUID-READ",
        fixture_path: "tests/fixtures/spec_027/despawn-animation.hex",
        body: include_str!("fixtures/spec_027/despawn-animation.hex"),
    },
    Case {
        opcode: 0x0278,
        direction: "S2C",
        payload: "SmsgPlayObjectSound",
        variant: "SmsgPlayObjectSound",
        fixture_id: "S027-0278-SC-OBJECT-SOUND-RAW-READ",
        fixture_path: "tests/fixtures/spec_027/play-object-sound.hex",
        body: include_str!("fixtures/spec_027/play-object-sound.hex"),
    },
    Case {
        opcode: 0x02A7,
        direction: "S2C",
        payload: "SmsgGameObjectResetState",
        variant: "SmsgGameObjectResetState",
        fixture_id: "S027-02A7-SC-RESET-GUID-READ",
        fixture_path: "tests/fixtures/spec_027/reset-state.hex",
        body: include_str!("fixtures/spec_027/reset-state.hex"),
    },
    Case {
        opcode: 0x02B8,
        direction: "S2C",
        payload: "SmsgAreaTriggerMessage",
        variant: "SmsgAreaTriggerMessage",
        fixture_id: "S027-02B8-SC-AREA-MESSAGE-HELLO-READ",
        fixture_path: "tests/fixtures/spec_027/area-trigger-message.hex",
        body: include_str!("fixtures/spec_027/area-trigger-message.hex"),
    },
    Case {
        opcode: 0x0481,
        direction: "C2S",
        payload: "CmsgGameObjectReportUse",
        variant: "GameObjectReportUse",
        fixture_id: "S027-0481-CS-REPORT-USE-HIGH-GUID-READ",
        fixture_path: "tests/fixtures/spec_027/report-use.hex",
        body: include_str!("fixtures/spec_027/report-use.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_027_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::gameobject::{}",
            case.payload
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
                    && row[6] == "SPEC-027"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-027 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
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
    assert_eq!(CASES.len(), 10);
}
