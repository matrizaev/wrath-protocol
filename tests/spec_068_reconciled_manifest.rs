//! Reconciled SPEC-026 and SPEC-033..041 manifest slices through public dispatch.

#![expect(
    clippy::expect_used,
    reason = "manifest and fixture rows are checked-in test data"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "checked-in coverage and manifest rows follow asserted fixed schemas"
)]
#![expect(
    clippy::panic,
    reason = "mismatched direction or dispatch rows are test-definition failures"
)]

use std::collections::BTreeSet;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::ServerDecodeContext;
use wrath_protocol::world::framing::{
    ServerWorldMessage, WorldDecodeLimits, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const COVERAGE: &str = include_str!("../specs/COVERAGE.md");
const CLIENT_DISPATCH: &str = include_str!("../src/world/framing/dispatch/mod.rs");
const SERVER_DISPATCH: &str = include_str!("../src/world/envelope/server_payload/mod.rs");
const OWNERS: &[&str] = &[
    "SPEC-026", "SPEC-033", "SPEC-034", "SPEC-035", "SPEC-036", "SPEC-037", "SPEC-038", "SPEC-040",
    "SPEC-041",
];

fn opcode(value: &str) -> u16 {
    u16::from_str_radix(
        value
            .strip_prefix("0x")
            .expect("opcode has hexadecimal prefix"),
        16,
    )
    .expect("opcode is hexadecimal")
}

fn body(path: &str) -> Vec<u8> {
    std::fs::read_to_string(path)
        .expect("manifest fixture path exists")
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture has hexadecimal octets"))
        .collect()
}

fn all_implemented_coverage_directions() -> BTreeSet<(u16, &'static str, String)> {
    let mut expected = BTreeSet::new();
    for line in COVERAGE.lines().filter(|line| line.starts_with("| `0x")) {
        let fields: Vec<&'static str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if fields.len() < 5 {
            continue;
        }
        let status = fields[4].to_ascii_lowercase();
        if (!status.starts_with("implemented") && !status.contains("codec is"))
            || (!fields[2].contains("C→S")
                && !fields[2].contains("S→C")
                && !fields[2].contains('↔'))
        {
            continue;
        }
        let owner = fields[3]
            .strip_prefix('[')
            .and_then(|value| value.split_once(']'))
            .map(|(owner, _)| owner)
            .expect("implemented coverage row has owner link");
        let raw_opcode = opcode(fields[0].trim_matches('`'));
        let bidirectional = fields[2].contains('↔');
        let client_to_server = bidirectional || fields[2].contains("C→S");
        let server_to_client = bidirectional || fields[2].contains("S→C");
        assert!(
            client_to_server || server_to_client,
            "unknown direction: {}",
            fields[2]
        );
        if client_to_server {
            expected.insert((raw_opcode, "C2S", owner.to_owned()));
        }
        if server_to_client {
            expected.insert((raw_opcode, "S2C", owner.to_owned()));
        }
    }
    expected
}

fn expected_coverage_directions() -> BTreeSet<(String, u16, &'static str)> {
    let mut expected = BTreeSet::new();
    for line in COVERAGE.lines().filter(|line| line.starts_with("| `0x")) {
        let fields: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if fields.len() < 5 {
            continue;
        }
        let Some(owner) = OWNERS.iter().find(|owner| fields[3].contains(**owner)) else {
            continue;
        };
        if !fields[4].to_ascii_lowercase().starts_with("implemented") {
            continue;
        }
        let raw_opcode = fields[0].trim_matches('`');
        let raw_opcode = opcode(raw_opcode);
        let directions: &[&str] = if fields[2].contains('↔') {
            &["C2S", "S2C"]
        } else if fields[2].contains('→') && fields[2].starts_with('C') {
            &["C2S"]
        } else if fields[2].contains('→') && fields[2].starts_with('S') {
            &["S2C"]
        } else {
            panic!("unexpected coverage direction: {}", fields[2]);
        };
        for direction in directions {
            expected.insert(((*owner).to_owned(), raw_opcode, *direction));
        }
    }
    expected
}

#[test]
fn preliminary_world_inventory_matches_manifest_direction_keys() {
    let expected = all_implemented_coverage_directions();
    let mut actual = BTreeSet::new();
    let mut client_to_server = 0;
    let mut server_to_client = 0;
    let mut login_rows = 0;

    for line in MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 10, "manifest row has fixed ten-column schema");
        if fields[0] == "protocol_family" {
            continue;
        }
        if fields[0] == "login" {
            login_rows += 1;
            continue;
        }
        let raw_opcode = opcode(fields[2]);
        let key = (raw_opcode, fields[3], fields[6].to_owned());
        assert!(actual.insert(key), "duplicate manifest direction");
        match fields[3] {
            "C2S" => client_to_server += 1,
            "S2C" => server_to_client += 1,
            direction => panic!("invalid world direction {direction}"),
        }
    }

    assert_eq!(expected.len(), 1_074);
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 1_074);
    assert_eq!((client_to_server, server_to_client), (465, 609));
    assert_eq!(login_rows, 16);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table-driven test checks coverage parity, source metadata, decode and encode"
)]
fn reconciled_manifest_directions_match_coverage_source_and_fixtures() {
    let expected = expected_coverage_directions();
    assert_eq!(expected.len(), 167);

    let mut actual = BTreeSet::new();
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for line in MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 10 || !OWNERS.contains(&fields[6]) {
            continue;
        }
        let raw_opcode = opcode(fields[2]);
        let direction = fields[3];
        let key = (fields[6].to_owned(), raw_opcode, direction);
        assert!(
            actual.insert(key.clone()),
            "duplicate manifest direction: {key:?}"
        );
        assert_eq!(fields[0], "world");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");

        let (expected_width, expected_context, type_prefix, variant_prefix, source) =
            match direction {
                "C2S" => (
                    "32",
                    "none",
                    "wrath_protocol::world::messages::",
                    "wrath_protocol::world::framing::ClientWorldMessage::",
                    CLIENT_DISPATCH,
                ),
                "S2C" => (
                    "16",
                    "empty",
                    "wrath_protocol::world::messages::",
                    "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::",
                    SERVER_DISPATCH,
                ),
                _ => panic!("invalid dispatch direction: {direction}"),
            };
        assert_eq!(fields[1], expected_width);
        assert_eq!(fields[7], expected_context);
        let type_path = fields[4]
            .strip_prefix(type_prefix)
            .expect("public payload type uses world message namespace");
        let (module, type_name) = type_path
            .rsplit_once("::")
            .expect("public payload type has module and type");
        let variant = fields[5]
            .strip_prefix(variant_prefix)
            .expect("dispatch variant uses public enum namespace");
        assert!(source.contains(&format!("{variant}({type_name}),")));
        assert!(source.contains(&format!("0x{raw_opcode:04X}")));
        assert!(source.contains(fields[6]));
        assert!(source.contains(&format!("use crate::world::messages::{module}")));

        for reference in fields[9].split(';') {
            let (fixture_id, path) = reference
                .split_once('@')
                .expect("fixture reference contains ID and path");
            assert!(path.starts_with("tests/fixtures/"));
            assert_ne!(fixture_id, "");
            let bytes = body(path);
            match direction {
                "C2S" => {
                    let client_opcode = ClientOpcode::new(u32::from(raw_opcode));
                    let decoded = decode_client_body(client_opcode, &bytes, &limits)
                        .unwrap_or_else(|error| {
                            panic!("{fixture_id} at {path} failed client dispatch: {error:?}")
                        });
                    assert_eq!(decoded.opcode(), client_opcode);
                    assert_eq!(
                        decoded
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("typed client message encodes"),
                        bytes,
                        "client witness {fixture_id}"
                    );
                }
                "S2C" => {
                    let server_opcode = ServerOpcode::new(raw_opcode);
                    let decoded = decode_server_body(server_opcode, &bytes, &limits, &context)
                        .unwrap_or_else(|error| {
                            panic!("{fixture_id} at {path} failed server dispatch: {error:?}")
                        });
                    assert!(
                        matches!(&decoded, ServerWorldMessage::Payload(_)),
                        "ordinary route decoded as envelope: {fixture_id}"
                    );
                    assert_eq!(decoded.opcode(), server_opcode);
                    assert_eq!(
                        decoded
                            .prepare_body(ZlibCompressionLevel::None)
                            .expect("typed server message prepares")
                            .body(),
                        bytes,
                        "server witness {fixture_id}"
                    );
                }
                _ => unreachable!("direction validated above"),
            }
        }
    }

    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 167);
}
