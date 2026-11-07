//! Manifest-driven SPEC-029 death and resurrection dispatch witnesses.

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

const CASES: [Case; 12] = [
    Case {
        opcode: 0x015B,
        direction: "S2C",
        payload: "SmsgResurrectRequest",
        variant: "SmsgResurrectRequest",
        fixture_id: "S029-015B-SC-RESURRECT-REQUEST-NAME-RAW-FLAGS",
        fixture_path: "tests/fixtures/spec_029/resurrect-request-name-and-raw-flags.hex",
        body: include_str!("fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"),
    },
    Case {
        opcode: 0x015C,
        direction: "C2S",
        payload: "CmsgResurrectResponse",
        variant: "ResurrectResponse",
        fixture_id: "S029-015C-CS-RESURRECT-RESPONSE-RAW-STATUS",
        fixture_path: "tests/fixtures/spec_029/resurrect-response-full-guid-raw-status.hex",
        body: include_str!("fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"),
    },
    Case {
        opcode: 0x01D2,
        direction: "C2S",
        payload: "CmsgReclaimCorpse",
        variant: "ReclaimCorpse",
        fixture_id: "S029-01D2-CS-RECLAIM-CORPSE-FULL-GUID",
        fixture_path: "tests/fixtures/spec_029/reclaim-corpse-full-guid.hex",
        body: include_str!("fixtures/spec_029/reclaim-corpse-full-guid.hex"),
    },
    Case {
        opcode: 0x021C,
        direction: "C2S",
        payload: "CmsgSpiritHealerActivate",
        variant: "SpiritHealerActivate",
        fixture_id: "S029-021C-CS-SPIRIT-HEALER-ACTIVATE-FULL-GUID",
        fixture_path: "tests/fixtures/spec_029/spirit-healer-activate-full-guid.hex",
        body: include_str!("fixtures/spec_029/spirit-healer-activate-full-guid.hex"),
    },
    Case {
        opcode: 0x0222,
        direction: "S2C",
        payload: "SmsgSpiritHealerConfirm",
        variant: "SmsgSpiritHealerConfirm",
        fixture_id: "S029-0222-SC-SPIRIT-HEALER-CONFIRM-FULL-GUID",
        fixture_path: "tests/fixtures/spec_029/spirit-healer-confirm-full-guid.hex",
        body: include_str!("fixtures/spec_029/spirit-healer-confirm-full-guid.hex"),
    },
    Case {
        opcode: 0x0252,
        direction: "S2C",
        payload: "SmsgResurrectFailed",
        variant: "SmsgResurrectFailed",
        fixture_id: "S029-0252-SC-RESURRECT-FAILED-EMPTY",
        fixture_path: "tests/fixtures/spec_029/resurrect-failed-empty.hex",
        body: include_str!("fixtures/spec_029/resurrect-failed-empty.hex"),
    },
    Case {
        opcode: 0x0269,
        direction: "S2C",
        payload: "SmsgCorpseReclaimDelay",
        variant: "SmsgCorpseReclaimDelay",
        fixture_id: "S029-0269-SC-CORPSE-RECLAIM-DELAY-MILLISECONDS",
        fixture_path: "tests/fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex",
        body: include_str!("fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"),
    },
    Case {
        opcode: 0x02B3,
        direction: "C2S",
        payload: "CmsgSelfRes",
        variant: "SelfRes",
        fixture_id: "S029-02B3-CS-SELF-RES-EMPTY",
        fixture_path: "tests/fixtures/spec_029/self-res-empty.hex",
        body: include_str!("fixtures/spec_029/self-res-empty.hex"),
    },
    Case {
        opcode: 0x0378,
        direction: "S2C",
        payload: "SmsgDeathReleaseLoc",
        variant: "SmsgDeathReleaseLoc",
        fixture_id: "S029-0378-SC-DEATH-RELEASE-RAW-F32-WORDS",
        fixture_path: "tests/fixtures/spec_029/death-release-location-raw-f32-words.hex",
        body: include_str!("fixtures/spec_029/death-release-location-raw-f32-words.hex"),
    },
    Case {
        opcode: 0x037A,
        direction: "S2C",
        payload: "SmsgForcedDeathUpdate",
        variant: "SmsgForcedDeathUpdate",
        fixture_id: "S029-037A-SC-FORCED-DEATH-UPDATE-EMPTY",
        fixture_path: "tests/fixtures/spec_029/forced-death-update-empty.hex",
        body: include_str!("fixtures/spec_029/forced-death-update-empty.hex"),
    },
    Case {
        opcode: 0x0494,
        direction: "S2C",
        payload: "SmsgPreResurrect",
        variant: "SmsgPreResurrect",
        fixture_id: "S029-0494-SC-PRE-RESURRECT-PACKED-GUID",
        fixture_path: "tests/fixtures/spec_029/pre-resurrect-packed-guid.hex",
        body: include_str!("fixtures/spec_029/pre-resurrect-packed-guid.hex"),
    },
    Case {
        opcode: 0x049C,
        direction: "C2S",
        payload: "CmsgHearthAndResurrect",
        variant: "HearthAndResurrect",
        fixture_id: "S029-049C-CS-HEARTH-AND-RESURRECT-EMPTY",
        fixture_path: "tests/fixtures/spec_029/hearth-and-resurrect-empty.hex",
        body: include_str!("fixtures/spec_029/hearth-and-resurrect-empty.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_029_manifest_direction_dispatches_its_owner_fixture() {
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
        let expected_payload = format!("wrath_protocol::world::messages::death::{}", case.payload);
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
                    && row[6] == "SPEC-029"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-029 {expected_opcode}");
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
    assert_eq!(CASES.len(), 12);
}
