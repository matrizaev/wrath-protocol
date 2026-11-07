//! Manifest-driven SPEC-022 transfer and teleport dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const BODY_TABLE: &str = include_str!("fixtures/spec_022/bodies.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    opcode: u16,
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    fixture_text: &'static str,
}

const CASES: [Case; 17] = [
    Case {
        opcode: 0x0008,
        direction: "C2S",
        payload: "CmsgWorldTeleport",
        variant: "WorldTeleport",
        fixture_id: "WORLD-TELEPORT-NATIVE-WRITER",
        fixture_path: "tests/fixtures/spec_022/world-teleport-native-writer.hex",
        fixture_text: include_str!("fixtures/spec_022/world-teleport-native-writer.hex"),
    },
    Case {
        opcode: 0x0009,
        direction: "C2S",
        payload: "CmsgTeleportToUnit",
        variant: "TeleportToUnit",
        fixture_id: "S022-0009-CS",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x003E,
        direction: "S2C",
        payload: "SmsgNewWorld",
        variant: "SmsgNewWorld",
        fixture_id: "S022-003E-SC",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x003F,
        direction: "S2C",
        payload: "SmsgTransferPending",
        variant: "SmsgTransferPending",
        fixture_id: "S022-003F-SC-ABSENT",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x0040,
        direction: "S2C",
        payload: "SmsgTransferAborted",
        variant: "SmsgTransferAborted",
        fixture_id: "S022-0040-SC-PLAIN",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x00C5,
        direction: "S2C",
        payload: "SmsgMoveTeleport",
        variant: "SmsgMoveTeleport",
        fixture_id: "MOVE-TELEPORT-SERVER-TO-CLIENT-BASE",
        fixture_path: "tests/fixtures/spec_022/msg-move-teleport-server-to-client.hex",
        fixture_text: include_str!("fixtures/spec_022/msg-move-teleport-server-to-client.hex"),
    },
    Case {
        opcode: 0x00C6,
        direction: "C2S",
        payload: "CmsgMoveTeleportCheat",
        variant: "MoveTeleportCheat",
        fixture_id: "S022-00C6-CS-NATIVE-PORT",
        fixture_path: "tests/fixtures/spec_022/teleport-cheat-client.hex",
        fixture_text: include_str!("fixtures/spec_022/teleport-cheat-client.hex"),
    },
    Case {
        opcode: 0x00C7,
        direction: "C2S",
        payload: "CmsgMoveTeleportAck",
        variant: "MoveTeleportAck",
        fixture_id: "S022-00C7-CS",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x00C7,
        direction: "S2C",
        payload: "SmsgMoveTeleportAck",
        variant: "SmsgMoveTeleportAck",
        fixture_id: "S022-00C7-SC",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x00DC,
        direction: "C2S",
        payload: "CmsgMoveWorldportAck",
        variant: "MoveWorldportAck",
        fixture_id: "S022-00DC-CS",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x0155,
        direction: "S2C",
        payload: "SmsgBindpointupdate",
        variant: "SmsgBindpointupdate",
        fixture_id: "S022-0155-SC",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x0157,
        direction: "S2C",
        payload: "SmsgBindzonereply",
        variant: "SmsgBindzonereply",
        fixture_id: "S022-0157-SC-TWO-WORDS",
        fixture_path: "tests/fixtures/spec_022/bind-zone-reply.hex",
        fixture_text: include_str!("fixtures/spec_022/bind-zone-reply.hex"),
    },
    Case {
        opcode: 0x0158,
        direction: "S2C",
        payload: "SmsgPlayerbound",
        variant: "SmsgPlayerbound",
        fixture_id: "S022-0158-SC",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x01B5,
        direction: "C2S",
        payload: "CmsgBinderActivate",
        variant: "BinderActivate",
        fixture_id: "S022-01B5-CS",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x0200,
        direction: "S2C",
        payload: "SmsgLfgTeleportDenied",
        variant: "SmsgLfgTeleportDenied",
        fixture_id: "S022-0200-SC",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
    Case {
        opcode: 0x02EB,
        direction: "S2C",
        payload: "SmsgBinderConfirm",
        variant: "SmsgBinderConfirm",
        fixture_id: "S022-02EB-SC-NO-AREA",
        fixture_path: "tests/fixtures/spec_022/binder-confirm.hex",
        fixture_text: include_str!("fixtures/spec_022/binder-confirm.hex"),
    },
    Case {
        opcode: 0x0370,
        direction: "C2S",
        payload: "CmsgLfgTeleport",
        variant: "LfgTeleport",
        fixture_id: "S022-0370-CS",
        fixture_path: "tests/fixtures/spec_022/bodies.tsv",
        fixture_text: BODY_TABLE,
    },
];

fn parse_body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn fixture_bytes(case: &Case) -> Vec<u8> {
    if case.fixture_path.ends_with("bodies.tsv") {
        let hex = case
            .fixture_text
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('|'))
            .find(|(id, _)| *id == case.fixture_id)
            .expect("manifest fixture ID exists in owner table")
            .1;
        parse_body(hex)
    } else {
        parse_body(case.fixture_text)
    }
}

#[test]
fn every_spec_022_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::transfer::{}",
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
                    && row[6] == "SPEC-022"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-022 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = fixture_bytes(case);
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
    assert_eq!(CASES.len(), 17);
}
