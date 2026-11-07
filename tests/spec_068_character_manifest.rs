//! Manifest-driven SPEC-015 character-service dispatch witnesses.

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

const CASES: [Case; 22] = [
    case(
        0x0036,
        "C2S",
        "CmsgCharCreate",
        "CharCreate",
        "S015-0036-CS-CMSG_CHAR_CREATE-BASE",
        "tests/fixtures/spec_015/cmsg-char-create.hex",
        include_str!("fixtures/spec_015/cmsg-char-create.hex"),
    ),
    case(
        0x0037,
        "C2S",
        "CmsgCharEnum",
        "CharEnum",
        "S015-0037-CS-CMSG_CHAR_ENUM-EMPTY",
        "tests/fixtures/spec_015/cmsg-char-enum-empty.hex",
        include_str!("fixtures/spec_015/cmsg-char-enum-empty.hex"),
    ),
    case(
        0x0038,
        "C2S",
        "CmsgCharDelete",
        "CharDelete",
        "S015-0038-CS-CMSG_CHAR_DELETE-HIGH-GUID",
        "tests/fixtures/spec_015/cmsg-char-delete.hex",
        include_str!("fixtures/spec_015/cmsg-char-delete.hex"),
    ),
    case(
        0x003D,
        "C2S",
        "CmsgPlayerLogin",
        "PlayerLogin",
        "S015-003D-CS-CMSG_PLAYER_LOGIN-HIGH-GUID",
        "tests/fixtures/spec_015/cmsg-player-login.hex",
        include_str!("fixtures/spec_015/cmsg-player-login.hex"),
    ),
    case(
        0x02C7,
        "C2S",
        "CmsgCharRename",
        "CharRename",
        "S015-02C7-CS-CMSG_CHAR_RENAME-BASE",
        "tests/fixtures/spec_015/cmsg-char-rename.hex",
        include_str!("fixtures/spec_015/cmsg-char-rename.hex"),
    ),
    case(
        0x038C,
        "C2S",
        "CmsgRealmSplit",
        "RealmSplit",
        "S015-038C-CS-CMSG_REALM_SPLIT-BASE",
        "tests/fixtures/spec_015/cmsg-realm-split.hex",
        include_str!("fixtures/spec_015/cmsg-realm-split.hex"),
    ),
    case(
        0x0426,
        "C2S",
        "CmsgAlterAppearance",
        "AlterAppearance",
        "S015-0426-CS-CMSG_ALTER_APPEARANCE-BASE",
        "tests/fixtures/spec_015/cmsg-alter-appearance.hex",
        include_str!("fixtures/spec_015/cmsg-alter-appearance.hex"),
    ),
    case(
        0x0473,
        "C2S",
        "CmsgCharCustomize",
        "CharCustomize",
        "S015-0473-CS-CMSG_CHAR_CUSTOMIZE-BASE",
        "tests/fixtures/spec_015/cmsg-char-customize.hex",
        include_str!("fixtures/spec_015/cmsg-char-customize.hex"),
    ),
    case(
        0x04D9,
        "C2S",
        "CmsgCharFactionChange",
        "CharFactionChange",
        "S015-04D9-CS-CMSG_CHAR_FACTION_CHANGE-BASE",
        "tests/fixtures/spec_015/cmsg-char-faction-change.hex",
        include_str!("fixtures/spec_015/cmsg-char-faction-change.hex"),
    ),
    case(
        0x04F8,
        "C2S",
        "CmsgCharRaceChange",
        "CharRaceChange",
        "S015-04F8-CS-CMSG_CHAR_RACE_CHANGE-BASE",
        "tests/fixtures/spec_015/cmsg-char-race-change.hex",
        include_str!("fixtures/spec_015/cmsg-char-race-change.hex"),
    ),
    case(
        0x003A,
        "S2C",
        "SmsgCharCreate",
        "SmsgCharCreate",
        "S015-003A-SC-SMSG_CHAR_CREATE-RAW-RESULT",
        "tests/fixtures/spec_015/smsg-char-create.hex",
        include_str!("fixtures/spec_015/smsg-char-create.hex"),
    ),
    case(
        0x003B,
        "S2C",
        "SmsgCharEnum",
        "SmsgCharEnum",
        "S015-003B-SC-SMSG_CHAR_ENUM-EMPTY",
        "tests/fixtures/spec_015/smsg-char-enum-empty.hex",
        include_str!("fixtures/spec_015/smsg-char-enum-empty.hex"),
    ),
    case(
        0x003C,
        "S2C",
        "SmsgCharDelete",
        "SmsgCharDelete",
        "S015-003C-SC-SMSG_CHAR_DELETE-RAW-RESULT",
        "tests/fixtures/spec_015/smsg-char-delete.hex",
        include_str!("fixtures/spec_015/smsg-char-delete.hex"),
    ),
    case(
        0x0041,
        "S2C",
        "SmsgCharacterLoginFailed",
        "SmsgCharacterLoginFailed",
        "S015-0041-SC-SMSG_CHARACTER_LOGIN_FAILED-RAW-RESULT",
        "tests/fixtures/spec_015/smsg-character-login-failed.hex",
        include_str!("fixtures/spec_015/smsg-character-login-failed.hex"),
    ),
    case(
        0x01E7,
        "S2C",
        "SmsgInvalidPromotionCode",
        "SmsgInvalidPromotionCode",
        "S015-01E7-SC-SMSG_INVALID_PROMOTION_CODE-EMPTY",
        "tests/fixtures/spec_015/smsg-invalid-promotion-code.hex",
        include_str!("fixtures/spec_015/smsg-invalid-promotion-code.hex"),
    ),
    case(
        0x0236,
        "S2C",
        "SmsgLoginVerifyWorld",
        "SmsgLoginVerifyWorld",
        "S015-0236-SC-SMSG_LOGIN_VERIFY_WORLD-BASE",
        "tests/fixtures/spec_015/smsg-login-verify-world.hex",
        include_str!("fixtures/spec_015/smsg-login-verify-world.hex"),
    ),
    case(
        0x02C8,
        "S2C",
        "SmsgCharRename",
        "SmsgCharRename",
        "S015-02C8-SC-SMSG_CHAR_RENAME-SUCCESS",
        "tests/fixtures/spec_015/smsg-char-rename-success.hex",
        include_str!("fixtures/spec_015/smsg-char-rename-success.hex"),
    ),
    case(
        0x038B,
        "S2C",
        "SmsgRealmSplit",
        "SmsgRealmSplit",
        "S015-038B-SC-SMSG_REALM_SPLIT-BASE",
        "tests/fixtures/spec_015/smsg-realm-split.hex",
        include_str!("fixtures/spec_015/smsg-realm-split.hex"),
    ),
    case(
        0x0427,
        "S2C",
        "SmsgEnableBarberShop",
        "SmsgEnableBarberShop",
        "S015-0427-SC-SMSG_ENABLE_BARBER_SHOP-EMPTY",
        "tests/fixtures/spec_015/smsg-enable-barber-shop.hex",
        include_str!("fixtures/spec_015/smsg-enable-barber-shop.hex"),
    ),
    case(
        0x0428,
        "S2C",
        "SmsgBarberShopResult",
        "SmsgBarberShopResult",
        "S015-0428-SC-SMSG_BARBER_SHOP_RESULT-BASE",
        "tests/fixtures/spec_015/smsg-barber-shop-result.hex",
        include_str!("fixtures/spec_015/smsg-barber-shop-result.hex"),
    ),
    case(
        0x0474,
        "S2C",
        "SmsgCharCustomize",
        "SmsgCharCustomize",
        "S015-0474-SC-SMSG_CHAR_CUSTOMIZE-SUCCESS",
        "tests/fixtures/spec_015/smsg-char-customize-success.hex",
        include_str!("fixtures/spec_015/smsg-char-customize-success.hex"),
    ),
    case(
        0x04DA,
        "S2C",
        "SmsgCharFactionChange",
        "SmsgCharFactionChange",
        "S015-04DA-SC-SMSG_CHAR_FACTION_CHANGE-SUCCESS",
        "tests/fixtures/spec_015/smsg-char-faction-change-success.hex",
        include_str!("fixtures/spec_015/smsg-char-faction-change-success.hex"),
    ),
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_015_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::character::{}",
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
                    && row[6] == "SPEC-015"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-015 {expected_opcode}");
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
    assert_eq!(CASES.len(), 22);
}
