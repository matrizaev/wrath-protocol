//! Manifest-driven SPEC-017 query and template public-dispatch witnesses.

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

const fn case(
    opcode: u16,
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
) -> Case {
    Case {
        opcode,
        direction,
        payload,
        variant,
        fixture_id,
        fixture_path,
        body,
    }
}

const CASES: [Case; 26] = [
    case(
        0x0050,
        "C2S",
        "CmsgNameQuery",
        "NameQuery",
        "S017-0050-CS-FULL-GUID-READ",
        "tests/fixtures/spec_017/name-request.hex",
        include_str!("fixtures/spec_017/name-request.hex"),
    ),
    case(
        0x0056,
        "C2S",
        "CmsgItemQuerySingle",
        "ItemQuerySingle",
        "S017-0056-CS-FIXED-READ",
        "tests/fixtures/spec_017/item-request.hex",
        include_str!("fixtures/spec_017/item-request.hex"),
    ),
    case(
        0x005A,
        "C2S",
        "CmsgPageTextQuery",
        "PageTextQuery",
        "S017-005A-CS-PAGE-GUID-READ",
        "tests/fixtures/spec_017/page-text-request.hex",
        include_str!("fixtures/spec_017/page-text-request.hex"),
    ),
    case(
        0x005E,
        "C2S",
        "CmsgGameobjectQuery",
        "GameobjectQuery",
        "S017-005E-CS-FIXED-READ",
        "tests/fixtures/spec_017/gameobject-request.hex",
        include_str!("fixtures/spec_017/gameobject-request.hex"),
    ),
    case(
        0x0060,
        "C2S",
        "CmsgCreatureQuery",
        "CreatureQuery",
        "S017-0060-CS-FIXED-READ",
        "tests/fixtures/spec_017/creature-request.hex",
        include_str!("fixtures/spec_017/creature-request.hex"),
    ),
    case(
        0x017F,
        "C2S",
        "CmsgNpcTextQuery",
        "NpcTextQuery",
        "S017-017F-CS-FIXED-READ",
        "tests/fixtures/spec_017/npc-text-request.hex",
        include_str!("fixtures/spec_017/npc-text-request.hex"),
    ),
    case(
        0x01CE,
        "C2S",
        "CmsgQueryTime",
        "QueryTime",
        "S017-01CE-CS-EMPTY-READ",
        "tests/fixtures/spec_017/empty.hex",
        include_str!("fixtures/spec_017/empty.hex"),
    ),
    case(
        0x0216,
        "C2S",
        "CmsgCorpseQuery",
        "CorpseQuery",
        "S017-0216-CS-EMPTY-READ",
        "tests/fixtures/spec_017/empty.hex",
        include_str!("fixtures/spec_017/empty.hex"),
    ),
    case(
        0x0243,
        "C2S",
        "CmsgItemTextQuery",
        "ItemTextQuery",
        "S017-0243-CS-FIXED-READ",
        "tests/fixtures/spec_017/item-text-request.hex",
        include_str!("fixtures/spec_017/item-text-request.hex"),
    ),
    case(
        0x02C4,
        "C2S",
        "CmsgItemNameQuery",
        "ItemNameQuery",
        "S017-02C4-CS-FIXED-READ",
        "tests/fixtures/spec_017/item-name-request.hex",
        include_str!("fixtures/spec_017/item-name-request.hex"),
    ),
    case(
        0x02E2,
        "C2S",
        "CmsgAreaSpiritHealerQuery",
        "AreaSpiritHealerQuery",
        "S017-02E2-CS-FULL-GUID-READ",
        "tests/fixtures/spec_017/area-spirit-healer-request.hex",
        include_str!("fixtures/spec_017/area-spirit-healer-request.hex"),
    ),
    case(
        0x04B6,
        "C2S",
        "CmsgCorpseMapPositionQuery",
        "CorpseMapPositionQuery",
        "S017-04B6-CS-FIXED-READ",
        "tests/fixtures/spec_017/corpse-map-request.hex",
        include_str!("fixtures/spec_017/corpse-map-request.hex"),
    ),
    case(
        0x04F6,
        "C2S",
        "CmsgWorldStateUiTimerUpdate",
        "WorldStateUiTimerUpdate",
        "S017-04F6-CS-EMPTY-READ",
        "tests/fixtures/spec_017/empty.hex",
        include_str!("fixtures/spec_017/empty.hex"),
    ),
    case(
        0x0051,
        "S2C",
        "SmsgNameQueryResponse",
        "SmsgNameQueryResponse",
        "S017-0051-SC-PRESENT-READ",
        "tests/fixtures/spec_017/name-present.hex",
        include_str!("fixtures/spec_017/name-present.hex"),
    ),
    case(
        0x0058,
        "S2C",
        "SmsgItemQuerySingleResponse",
        "SmsgItemQuerySingleResponse",
        "S017-0058-SC-PRESENT-READ",
        "tests/fixtures/spec_017/item-present.hex",
        include_str!("fixtures/spec_017/item-present.hex"),
    ),
    case(
        0x005B,
        "S2C",
        "SmsgPageTextQueryResponse",
        "SmsgPageTextQueryResponse",
        "S017-005B-SC-EMPTY-PRESENT-READ",
        "tests/fixtures/spec_017/page-text-present.hex",
        include_str!("fixtures/spec_017/page-text-present.hex"),
    ),
    case(
        0x005F,
        "S2C",
        "SmsgGameobjectQueryResponse",
        "SmsgGameobjectQueryResponse",
        "S017-005F-SC-PRESENT-READ",
        "tests/fixtures/spec_017/gameobject-present.hex",
        include_str!("fixtures/spec_017/gameobject-present.hex"),
    ),
    case(
        0x0061,
        "S2C",
        "SmsgCreatureQueryResponse",
        "SmsgCreatureQueryResponse",
        "S017-0061-SC-PRESENT-READ",
        "tests/fixtures/spec_017/creature-present.hex",
        include_str!("fixtures/spec_017/creature-present.hex"),
    ),
    case(
        0x0115,
        "S2C",
        "SmsgInspectResultsUpdate",
        "SmsgInspectResultsUpdate",
        "S017-0115-SC-SPARSE-READ",
        "tests/fixtures/spec_017/inspect-sparse.hex",
        include_str!("fixtures/spec_017/inspect-sparse.hex"),
    ),
    case(
        0x0147,
        "S2C",
        "SmsgInstanceLockWarningQuery",
        "SmsgInstanceLockWarningQuery",
        "S017-0147-SC-RAW-READ",
        "tests/fixtures/spec_017/instance-lock-warning.hex",
        include_str!("fixtures/spec_017/instance-lock-warning.hex"),
    ),
    case(
        0x01CF,
        "S2C",
        "SmsgQueryTimeResponse",
        "SmsgQueryTimeResponse",
        "S017-01CF-SC-TWO-WORDS-READ",
        "tests/fixtures/spec_017/query-time-response.hex",
        include_str!("fixtures/spec_017/query-time-response.hex"),
    ),
    case(
        0x0216,
        "S2C",
        "SmsgCorpseQuery",
        "SmsgCorpseQuery",
        "S017-0216-SC-FOUND-READ",
        "tests/fixtures/spec_017/corpse-found.hex",
        include_str!("fixtures/spec_017/corpse-found.hex"),
    ),
    case(
        0x0244,
        "S2C",
        "SmsgItemTextQueryResponse",
        "SmsgItemTextQueryResponse",
        "S017-0244-SC-PRESENT-READ",
        "tests/fixtures/spec_017/item-text-present.hex",
        include_str!("fixtures/spec_017/item-text-present.hex"),
    ),
    case(
        0x02C5,
        "S2C",
        "SmsgItemNameQueryResponse",
        "SmsgItemNameQueryResponse",
        "S017-02C5-SC-PRESENT-READ",
        "tests/fixtures/spec_017/item-name-present.hex",
        include_str!("fixtures/spec_017/item-name-present.hex"),
    ),
    case(
        0x04B7,
        "S2C",
        "SmsgCorpseMapPositionQueryResponse",
        "SmsgCorpseMapPositionQueryResponse",
        "S017-04B7-SC-FIXED-READ",
        "tests/fixtures/spec_017/corpse-map-response.hex",
        include_str!("fixtures/spec_017/corpse-map-response.hex"),
    ),
    case(
        0x04F7,
        "S2C",
        "SmsgWorldStateUiTimerUpdate",
        "SmsgWorldStateUiTimerUpdate",
        "S017-04F7-SC-TIME-READ",
        "tests/fixtures/spec_017/ui-time-response.hex",
        include_str!("fixtures/spec_017/ui-time-response.hex"),
    ),
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_017_manifest_direction_dispatches_its_owner_fixture() {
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
        let expected_payload = format!("wrath_protocol::world::messages::query::{}", case.payload);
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
                    && row[6] == "SPEC-017"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-017 {expected_opcode}");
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
            assert!(format!("{message:?}").starts_with(&format!("{}(", case.variant)));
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
    assert_eq!(CASES.len(), 26);
}
