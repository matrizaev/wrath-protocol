//! Manifest-driven SPEC-030 spell dispatch witnesses.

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

const CASES: [Case; 20] = [
    Case {
        opcode: 0x012E,
        direction: "C2S",
        payload: "CmsgCastSpell",
        variant: "CastSpell",
        fixture_id: "S030-012E-CS-CAST-REQUEST-RAW-TARGETS",
        fixture_path: "tests/fixtures/spec_030/cast-spell-no-trajectory.hex",
        body: include_str!("fixtures/spec_030/cast-spell-no-trajectory.hex"),
    },
    Case {
        opcode: 0x012F,
        direction: "C2S",
        payload: "CmsgCancelCast",
        variant: "CancelCast",
        fixture_id: "S030-012F-CS-CANCEL-RAW",
        fixture_path: "tests/fixtures/spec_030/cancel-cast.hex",
        body: include_str!("fixtures/spec_030/cancel-cast.hex"),
    },
    Case {
        opcode: 0x0130,
        direction: "S2C",
        payload: "SmsgCastFailed",
        variant: "SmsgCastFailed",
        fixture_id: "S030-0130-SC-CAST-FAILED-RAW-TAILS",
        fixture_path: "tests/fixtures/spec_030/cast-failed-details.hex",
        body: include_str!("fixtures/spec_030/cast-failed-details.hex"),
    },
    Case {
        opcode: 0x0131,
        direction: "S2C",
        payload: "SmsgSpellStart",
        variant: "SmsgSpellStart",
        fixture_id: "S030-0131-SC-SPELL-START-NATIVE-TARGET-128",
        fixture_path: "tests/fixtures/spec_030/spell-start-all-fields.hex",
        body: include_str!("fixtures/spec_030/spell-start-all-fields.hex"),
    },
    Case {
        opcode: 0x0132,
        direction: "S2C",
        payload: "SmsgSpellGo",
        variant: "SmsgSpellGo",
        fixture_id: "S030-0132-SC-SPELL-GO-NATIVE-TARGET-128",
        fixture_path: "tests/fixtures/spec_030/spell-go-all-fields.hex",
        body: include_str!("fixtures/spec_030/spell-go-all-fields.hex"),
    },
    Case {
        opcode: 0x0133,
        direction: "S2C",
        payload: "SmsgSpellFailure",
        variant: "SmsgSpellFailure",
        fixture_id: "S030-0133-SC-FAILURE-PACKED-GUID",
        fixture_path: "tests/fixtures/spec_030/spell-failure.hex",
        body: include_str!("fixtures/spec_030/spell-failure.hex"),
    },
    Case {
        opcode: 0x0138,
        direction: "S2C",
        payload: "SmsgPetCastFailed",
        variant: "SmsgPetCastFailed",
        fixture_id: "S030-0138-SC-PET-CAST-FAILED-TWO-RAW-TAILS",
        fixture_path: "tests/fixtures/spec_030/pet-cast-failed.hex",
        body: include_str!("fixtures/spec_030/pet-cast-failed.hex"),
    },
    Case {
        opcode: 0x0139,
        direction: "S2C",
        payload: "SmsgChannelStart",
        variant: "SmsgChannelStart",
        fixture_id: "S030-0139-SC-CHANNEL-START",
        fixture_path: "tests/fixtures/spec_030/channel-start.hex",
        body: include_str!("fixtures/spec_030/channel-start.hex"),
    },
    Case {
        opcode: 0x013A,
        direction: "S2C",
        payload: "SmsgChannelUpdate",
        variant: "SmsgChannelUpdate",
        fixture_id: "S030-013A-SC-CHANNEL-UPDATE",
        fixture_path: "tests/fixtures/spec_030/channel-update.hex",
        body: include_str!("fixtures/spec_030/channel-update.hex"),
    },
    Case {
        opcode: 0x013B,
        direction: "C2S",
        payload: "CmsgCancelChanneling",
        variant: "CancelChanneling",
        fixture_id: "S030-013B-CS-CANCEL-CHANNELING",
        fixture_path: "tests/fixtures/spec_030/cancel-channeling.hex",
        body: include_str!("fixtures/spec_030/cancel-channeling.hex"),
    },
    Case {
        opcode: 0x014D,
        direction: "S2C",
        payload: "SmsgResumeCastBar",
        variant: "SmsgResumeCastBar",
        fixture_id: "S030-014D-SC-RESUME-CAST-BAR",
        fixture_path: "tests/fixtures/spec_030/resume-cast-bar.hex",
        body: include_str!("fixtures/spec_030/resume-cast-bar.hex"),
    },
    Case {
        opcode: 0x01E2,
        direction: "S2C",
        payload: "SmsgSpellDelayed",
        variant: "SmsgSpellDelayed",
        fixture_id: "S030-01E2-SC-SPELL-DELAYED-PACKED-GUID",
        fixture_path: "tests/fixtures/spec_030/spell-delayed.hex",
        body: include_str!("fixtures/spec_030/spell-delayed.hex"),
    },
    Case {
        opcode: 0x01F0,
        direction: "C2S",
        payload: "CmsgPetCastSpell",
        variant: "PetCastSpell",
        fixture_id: "S030-01F0-CS-PET-CAST-BASE",
        fixture_path: "tests/fixtures/spec_030/pet-cast-request.hex",
        body: include_str!("fixtures/spec_030/pet-cast-request.hex"),
    },
    Case {
        opcode: 0x02A6,
        direction: "S2C",
        payload: "SmsgSpellFailedOther",
        variant: "SmsgSpellFailedOther",
        fixture_id: "S030-02A6-SC-FAILED-OTHER-SPARSE-GUID",
        fixture_path: "tests/fixtures/spec_030/spell-failed-other.hex",
        body: include_str!("fixtures/spec_030/spell-failed-other.hex"),
    },
    Case {
        opcode: 0x0330,
        direction: "S2C",
        payload: "SmsgSpellUpdateChainTargets",
        variant: "SmsgSpellUpdateChainTargets",
        fixture_id: "S030-0330-SC-CHAIN-TARGETS",
        fixture_path: "tests/fixtures/spec_030/chain-targets.hex",
        body: include_str!("fixtures/spec_030/chain-targets.hex"),
    },
    Case {
        opcode: 0x03F8,
        direction: "C2S",
        payload: "CmsgSpellClick",
        variant: "SpellClick",
        fixture_id: "S030-03F8-CS-SPELLCLICK",
        fixture_path: "tests/fixtures/spec_030/spell-click.hex",
        body: include_str!("fixtures/spec_030/spell-click.hex"),
    },
    Case {
        opcode: 0x0462,
        direction: "C2S",
        payload: "CmsgUpdateMissileTrajectory",
        variant: "UpdateMissileTrajectory",
        fixture_id: "S030-0462-CS-MISSILE-TRAJECTORY-BASE",
        fixture_path: "tests/fixtures/spec_030/missile-trajectory.hex",
        body: include_str!("fixtures/spec_030/missile-trajectory.hex"),
    },
    Case {
        opcode: 0x048E,
        direction: "S2C",
        payload: "SmsgNotifyDestLocSpellCast",
        variant: "SmsgNotifyDestLocSpellCast",
        fixture_id: "S030-048E-SC-DEST-LOC-NOTIFICATION",
        fixture_path: "tests/fixtures/spec_030/notify-dest-loc-spell-cast.hex",
        body: include_str!("fixtures/spec_030/notify-dest-loc-spell-cast.hex"),
    },
    Case {
        opcode: 0x04BE,
        direction: "C2S",
        payload: "CmsgUpdateProjectilePosition",
        variant: "UpdateProjectilePosition",
        fixture_id: "S030-04BE-CS-PROJECTILE-POSITION",
        fixture_path: "tests/fixtures/spec_030/projectile-position-client.hex",
        body: include_str!("fixtures/spec_030/projectile-position-client.hex"),
    },
    Case {
        opcode: 0x04BF,
        direction: "S2C",
        payload: "SmsgSetProjectilePosition",
        variant: "SmsgSetProjectilePosition",
        fixture_id: "S030-04BF-SC-PROJECTILE-POSITION",
        fixture_path: "tests/fixtures/spec_030/projectile-position-server.hex",
        body: include_str!("fixtures/spec_030/projectile-position-server.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_030_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(1024);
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
            "wrath_protocol::world::messages::spell_cast::{}",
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
                    && row[6] == "SPEC-030"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-030 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let fixture_body = if case.opcode == 0x0130 {
            case.body
                .lines()
                .nth(2)
                .expect("cast-failure fixture contains its third independent shape")
        } else {
            case.body
        };
        let bytes = body(fixture_body);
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
    assert_eq!(CASES.len(), 20);
}
