//! Manifest-driven SPEC-050/SPEC-058/SPEC-065 public-dispatch witnesses.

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
    owner: &'static str,
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

#[expect(
    clippy::too_many_arguments,
    reason = "fixture case keeps owner, direction, route, and literal mapping explicit"
)]
const fn case(
    owner: &'static str,
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
) -> Case {
    Case {
        owner,
        opcode,
        direction,
        module,
        payload,
        variant,
        fixture_id,
        fixture_path,
        body,
    }
}

const CASES: [Case; 16] = [
    case(
        "SPEC-050",
        0x0125,
        "C2S",
        "progression",
        "CmsgSetFactionAtwar",
        "SetFactionAtwar",
        "REP-ATWAR-RAW",
        "tests/fixtures/spec_050/atwar-raw.hex",
        include_str!("fixtures/spec_050/atwar-raw.hex"),
    ),
    case(
        "SPEC-050",
        0x0317,
        "C2S",
        "progression",
        "CmsgSetFactionInactive",
        "SetFactionInactive",
        "REP-INACTIVE-RAW",
        "tests/fixtures/spec_050/inactive-raw.hex",
        include_str!("fixtures/spec_050/inactive-raw.hex"),
    ),
    case(
        "SPEC-050",
        0x0318,
        "C2S",
        "progression",
        "CmsgSetWatchedFaction",
        "SetWatchedFaction",
        "REP-WATCH-NONE",
        "tests/fixtures/spec_050/watch-none.hex",
        include_str!("fixtures/spec_050/watch-none.hex"),
    ),
    case(
        "SPEC-050",
        0x0122,
        "S2C",
        "progression",
        "SmsgInitializeFactions",
        "SmsgInitializeFactions",
        "REP-INIT-ZERO",
        "tests/fixtures/spec_050/initialize-count-zero.hex",
        include_str!("fixtures/spec_050/initialize-count-zero.hex"),
    ),
    case(
        "SPEC-050",
        0x0123,
        "S2C",
        "progression",
        "SmsgSetFactionVisible",
        "SmsgSetFactionVisible",
        "REP-VISIBLE-32",
        "tests/fixtures/spec_050/visible-32.hex",
        include_str!("fixtures/spec_050/visible-32.hex"),
    ),
    case(
        "SPEC-050",
        0x0124,
        "S2C",
        "progression",
        "SmsgSetFactionStanding",
        "SmsgSetFactionStanding",
        "REP-STANDING-TWO-RAW",
        "tests/fixtures/spec_050/standing-two-records.hex",
        include_str!("fixtures/spec_050/standing-two-records.hex"),
    ),
    case(
        "SPEC-050",
        0x01D0,
        "S2C",
        "progression",
        "SmsgLogXpGain",
        "SmsgLogXpGain",
        "XP-LOG-KILL-RAW-FLOAT",
        "tests/fixtures/spec_050/xp-gain-kill-raw-float.hex",
        include_str!("fixtures/spec_050/xp-gain-kill-raw-float.hex"),
    ),
    case(
        "SPEC-050",
        0x01D4,
        "S2C",
        "progression",
        "SmsgLevelUpInfo",
        "SmsgLevelUpInfo",
        "XP-LEVELUP-ALL-WORDS",
        "tests/fixtures/spec_050/level-up-all-words.hex",
        include_str!("fixtures/spec_050/level-up-all-words.hex"),
    ),
    case(
        "SPEC-050",
        0x01F8,
        "S2C",
        "progression",
        "SmsgExplorationExperience",
        "SmsgExplorationExperience",
        "XP-EXPLORATION-RAW",
        "tests/fixtures/spec_050/exploration-experience-raw.hex",
        include_str!("fixtures/spec_050/exploration-experience-raw.hex"),
    ),
    case(
        "SPEC-050",
        0x02A5,
        "S2C",
        "progression",
        "SmsgSetForcedReactions",
        "SmsgSetForcedReactions",
        "REP-FORCED-EMPTY",
        "tests/fixtures/spec_050/forced-empty.hex",
        include_str!("fixtures/spec_050/forced-empty.hex"),
    ),
    case(
        "SPEC-050",
        0x0313,
        "S2C",
        "progression",
        "SmsgSetFactionAtwar",
        "SmsgSetFactionAtwar",
        "REP-ATWAR-SERVER-RAW",
        "tests/fixtures/spec_050/atwar-server-raw.hex",
        include_str!("fixtures/spec_050/atwar-server-raw.hex"),
    ),
    case(
        "SPEC-050",
        0x04ED,
        "S2C",
        "progression",
        "SmsgToggleXpGain",
        "SmsgToggleXpGain",
        "XP-TOGGLE-FF",
        "tests/fixtures/spec_050/xp-toggle-raw-ff.hex",
        include_str!("fixtures/spec_050/xp-toggle-raw-ff.hex"),
    ),
    case(
        "SPEC-058",
        0x02E7,
        "C2S",
        "warden",
        "CmsgWardenData",
        "WardenData",
        "S058-02E7-CS-MIXED",
        "tests/fixtures/spec_058/cmsg-mixed.hex",
        include_str!("fixtures/spec_058/cmsg-mixed.hex"),
    ),
    case(
        "SPEC-058",
        0x02E6,
        "S2C",
        "warden",
        "SmsgWardenData",
        "SmsgWardenData",
        "S058-02E6-SC-MIXED",
        "tests/fixtures/spec_058/smsg-mixed.hex",
        include_str!("fixtures/spec_058/smsg-mixed.hex"),
    ),
    case(
        "SPEC-065",
        0x0508,
        "C2S",
        "legacy_service",
        "CmsgSetAllowLowLevelRaid1",
        "SetAllowLowLevelRaid1",
        "S065-0508-CS-SETTING-0",
        "tests/fixtures/spec_065/set-allow-low-level-raid1-0.hex",
        include_str!("fixtures/spec_065/set-allow-low-level-raid1-0.hex"),
    ),
    case(
        "SPEC-065",
        0x0509,
        "C2S",
        "legacy_service",
        "CmsgSetAllowLowLevelRaid2",
        "SetAllowLowLevelRaid2",
        "S065-0509-CS-SETTING-0",
        "tests/fixtures/spec_065/set-allow-low-level-raid2-0.hex",
        include_str!("fixtures/spec_065/set-allow-low-level-raid2-0.hex"),
    ),
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_reviewed_slice_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::{}::{}",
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
                    && row[6] == case.owner
                    && row[2] == expected_opcode
                    && row[3] == case.direction
            })
            .collect();
        assert_eq!(matching.len(), 1, "{} {expected_opcode}", case.owner);
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
        match case.direction {
            "C2S" => {
                let opcode = ClientOpcode::new(u32::from(case.opcode));
                let message = decode_client_body(opcode, &bytes, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                assert!(format!("{message:?}").starts_with(&format!("{}(", case.variant)));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest client message encodes"),
                    bytes
                );
            }
            "S2C" => {
                let opcode = ServerOpcode::new(case.opcode);
                let message = decode_server_body(opcode, &bytes, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let wrath_protocol::world::framing::ServerWorldMessage::Payload(payload) = &message
                else {
                    panic!("owner fixture decodes as one typed payload");
                };
                assert!(format!("{payload:?}").starts_with(&format!("{}(", case.variant)));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest server message encodes"),
                    bytes
                );
            }
            direction => panic!("unexpected direction {direction}"),
        }
    }
    assert_eq!(CASES.len(), 16);
}
