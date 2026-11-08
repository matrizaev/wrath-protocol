//! Exhaustive SPEC-031 manifest witnesses through public dispatch.

#![expect(
    clippy::expect_used,
    reason = "manifest and fixture rows are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "manifest mismatches are test-definition failures"
)]

use std::collections::BTreeSet;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::ServerDecodeContext;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const MESSAGES: &str = include_str!("fixtures/spec_031/messages.hex");

const CLIENT: &[(u16, &str, &str)] = &[
    (0x0136, "CmsgCancelAura", "CancelAura"),
    (0x026D, "CmsgCancelAutoRepeatSpell", "CancelAutoRepeatSpell"),
    (0x027A, "CmsgFarSight", "FarSight"),
    (0x029B, "CmsgCancelGrowthAura", "CancelGrowthAura"),
    (0x02AC, "CmsgSummonResponse", "SummonResponse"),
    (0x0379, "CmsgCancelTempEnchantment", "CancelTempEnchantment"),
    (0x0401, "CmsgGetMirrorimageData", "GetMirrorimageData"),
    (0x0414, "CmsgTotemDestroyed", "TotemDestroyed"),
];

const SERVER: &[(u16, &str, &str)] = &[
    (0x0134, "SmsgSpellCooldown", "SmsgSpellCooldown"),
    (0x0135, "SmsgCooldownEvent", "SmsgCooldownEvent"),
    (0x014F, "SmsgSpellBreakLog", "SmsgSpellBreakLog"),
    (0x0152, "SmsgBreakTarget", "SmsgBreakTarget"),
    (0x01C8, "SmsgFishNotHooked", "SmsgFishNotHooked"),
    (0x01C9, "SmsgFishEscaped", "SmsgFishEscaped"),
    (0x01D9, "SmsgStartMirrorTimer", "SmsgStartMirrorTimer"),
    (0x01DA, "SmsgPauseMirrorTimer", "SmsgPauseMirrorTimer"),
    (0x01DB, "SmsgStopMirrorTimer", "SmsgStopMirrorTimer"),
    (0x01DE, "SmsgClearCooldown", "SmsgClearCooldown"),
    (0x01F3, "SmsgPlaySpellVisual", "SmsgPlaySpellVisual"),
    (0x01F7, "SmsgPlaySpellImpact", "SmsgPlaySpellImpact"),
    (
        0x020D,
        "SmsgClearFarSightImmediate",
        "SmsgClearFarSightImmediate",
    ),
    (
        0x0266,
        "SmsgSetFlatSpellModifier",
        "SmsgSetFlatSpellModifier",
    ),
    (0x0267, "SmsgSetPctSpellModifier", "SmsgSetPctSpellModifier"),
    (0x029C, "SmsgCancelAutoRepeat", "SmsgCancelAutoRepeat"),
    (0x02AB, "SmsgSummonRequest", "SmsgSummonRequest"),
    (0x02B4, "SmsgFeignDeathResisted", "SmsgFeignDeathResisted"),
    (0x02BC, "SmsgPlayerSkinned", "SmsgPlayerSkinned"),
    (0x039D, "SmsgUpdateComboPoints", "SmsgUpdateComboPoints"),
    (0x03BF, "SmsgClearTarget", "SmsgClearTarget"),
    (0x0402, "SmsgMirrorimageData", "SmsgMirrorimageData"),
    (0x0413, "SmsgTotemCreated", "SmsgTotemCreated"),
    (0x047F, "SmsgHealthUpdate", "SmsgHealthUpdate"),
    (0x0480, "SmsgPowerUpdate", "SmsgPowerUpdate"),
    (0x0486, "SmsgConvertRune", "SmsgConvertRune"),
    (0x0487, "SmsgResyncRunes", "SmsgResyncRunes"),
    (0x0488, "SmsgAddRunePower", "SmsgAddRunePower"),
    (0x0491, "SmsgModifyCooldown", "SmsgModifyCooldown"),
    (0x0495, "SmsgAuraUpdateAll", "SmsgAuraUpdateAll"),
    (0x0496, "SmsgAuraUpdate", "SmsgAuraUpdate"),
];

fn fixture(id: &str, path: &str) -> Vec<u8> {
    let text = match path {
        "tests/fixtures/spec_031/messages.hex" => MESSAGES
            .lines()
            .find_map(|line| {
                let (fixture_id, bytes) = line.split_once('|')?;
                (fixture_id == id).then_some(bytes)
            })
            .expect("SPEC-031 message fixture ID exists"),
        "tests/fixtures/spec_031/spell-cooldown-empty.hex" => {
            assert_eq!(id, "S031-0134-SC-EMPTY-READ");
            include_str!("fixtures/spec_031/spell-cooldown-empty.hex")
        }
        "tests/fixtures/spec_031/spell-cooldown-two.hex" => {
            assert_eq!(id, "S031-0134-SC-MULTI-READ");
            include_str!("fixtures/spec_031/spell-cooldown-two.hex")
        }
        "tests/fixtures/spec_031/aura-update-all-mixed.hex" => {
            assert_eq!(id, "S031-0495-SC-MIXED-READ");
            include_str!("fixtures/spec_031/aura-update-all-mixed.hex")
        }
        "tests/fixtures/spec_031/clear-target.hex" => {
            assert_eq!(id, "S031-03BF-SC-FULL-GUID-READ");
            include_str!("fixtures/spec_031/clear-target.hex")
        }
        _ => panic!("unknown SPEC-031 fixture path: {path}"),
    };
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture contains hexadecimal octets"))
        .collect()
}

fn client_variant_matches(opcode: u16, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0136 => matches!(message, ClientWorldMessage::CancelAura(_)),
        0x026D => matches!(message, ClientWorldMessage::CancelAutoRepeatSpell(_)),
        0x027A => matches!(message, ClientWorldMessage::FarSight(_)),
        0x029B => matches!(message, ClientWorldMessage::CancelGrowthAura(_)),
        0x02AC => matches!(message, ClientWorldMessage::SummonResponse(_)),
        0x0379 => matches!(message, ClientWorldMessage::CancelTempEnchantment(_)),
        0x0401 => matches!(message, ClientWorldMessage::GetMirrorimageData(_)),
        0x0414 => matches!(message, ClientWorldMessage::TotemDestroyed(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, message: &ServerWorldMessage) -> bool {
    let ServerWorldMessage::Payload(payload) = message else {
        return false;
    };
    match opcode {
        0x0134 => matches!(payload, ServerWorldPayload::SmsgSpellCooldown(_)),
        0x0135 => matches!(payload, ServerWorldPayload::SmsgCooldownEvent(_)),
        0x014F => matches!(payload, ServerWorldPayload::SmsgSpellBreakLog(_)),
        0x0152 => matches!(payload, ServerWorldPayload::SmsgBreakTarget(_)),
        0x01C8 => matches!(payload, ServerWorldPayload::SmsgFishNotHooked(_)),
        0x01C9 => matches!(payload, ServerWorldPayload::SmsgFishEscaped(_)),
        0x01D9 => matches!(payload, ServerWorldPayload::SmsgStartMirrorTimer(_)),
        0x01DA => matches!(payload, ServerWorldPayload::SmsgPauseMirrorTimer(_)),
        0x01DB => matches!(payload, ServerWorldPayload::SmsgStopMirrorTimer(_)),
        0x01DE => matches!(payload, ServerWorldPayload::SmsgClearCooldown(_)),
        0x01F3 => matches!(payload, ServerWorldPayload::SmsgPlaySpellVisual(_)),
        0x01F7 => matches!(payload, ServerWorldPayload::SmsgPlaySpellImpact(_)),
        0x020D => matches!(payload, ServerWorldPayload::SmsgClearFarSightImmediate(_)),
        0x0266 => matches!(payload, ServerWorldPayload::SmsgSetFlatSpellModifier(_)),
        0x0267 => matches!(payload, ServerWorldPayload::SmsgSetPctSpellModifier(_)),
        0x029C => matches!(payload, ServerWorldPayload::SmsgCancelAutoRepeat(_)),
        0x02AB => matches!(payload, ServerWorldPayload::SmsgSummonRequest(_)),
        0x02B4 => matches!(payload, ServerWorldPayload::SmsgFeignDeathResisted(_)),
        0x02BC => matches!(payload, ServerWorldPayload::SmsgPlayerSkinned(_)),
        0x039D => matches!(payload, ServerWorldPayload::SmsgUpdateComboPoints(_)),
        0x03BF => matches!(payload, ServerWorldPayload::SmsgClearTarget(_)),
        0x0402 => matches!(payload, ServerWorldPayload::SmsgMirrorimageData(_)),
        0x0413 => matches!(payload, ServerWorldPayload::SmsgTotemCreated(_)),
        0x047F => matches!(payload, ServerWorldPayload::SmsgHealthUpdate(_)),
        0x0480 => matches!(payload, ServerWorldPayload::SmsgPowerUpdate(_)),
        0x0486 => matches!(payload, ServerWorldPayload::SmsgConvertRune(_)),
        0x0487 => matches!(payload, ServerWorldPayload::SmsgResyncRunes(_)),
        0x0488 => matches!(payload, ServerWorldPayload::SmsgAddRunePower(_)),
        0x0491 => matches!(payload, ServerWorldPayload::SmsgModifyCooldown(_)),
        0x0495 => matches!(payload, ServerWorldPayload::SmsgAuraUpdateAll(_)),
        0x0496 => matches!(payload, ServerWorldPayload::SmsgAuraUpdate(_)),
        _ => false,
    }
}

#[test]
fn every_spec031_manifest_row_matches_typed_dispatch_and_owner_literals() {
    let rows: Vec<Vec<&'static str>> = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| -> Vec<&'static str> { line.split('\t').collect() })
        .filter(|fields| fields.get(6).copied() == Some("SPEC-031"))
        .collect();
    assert_eq!(rows.len(), 39);
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut directions = BTreeSet::new();

    for row in rows {
        let opcode = u16::from_str_radix(
            row[2].strip_prefix("0x").expect("hex opcode prefix").trim(),
            16,
        )
        .expect("manifest opcode is hexadecimal");
        assert_eq!(row[0], "world");
        assert_eq!(row[6], "SPEC-031");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        let raw_opcode = opcode;
        assert!(
            directions.insert((opcode, row[3])),
            "duplicate direction row"
        );

        let expected = match row[3] {
            "C2S" => CLIENT
                .iter()
                .find(|(candidate, _, _)| *candidate == opcode)
                .map(|(_, ty, variant)| {
                    (
                        format!("wrath_protocol::world::messages::spell_state::{ty}"),
                        format!("wrath_protocol::world::framing::ClientWorldMessage::{variant}"),
                        "none",
                    )
                })
                .expect("C2S opcode belongs to SPEC-031 client inventory"),
            "S2C" => SERVER
                .iter()
                .find(|(candidate, _, _)| *candidate == opcode)
                .map(|(_, ty, variant)| {
                    (
                        format!("wrath_protocol::world::messages::spell_state::{ty}"),
                        format!("wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant}"),
                        "empty",
                    )
                })
                .expect("S2C opcode belongs to SPEC-031 server inventory"),
            direction => panic!("invalid manifest direction {direction}"),
        };
        assert_eq!(row[4], expected.0);
        assert_eq!(row[5], expected.1);
        assert_eq!(row[7], expected.2);

        for reference in row[9].split(';') {
            let (fixture_id, path) = reference
                .split_once('@')
                .expect("fixture reference contains ID and path");
            let body = fixture(fixture_id, path);
            match row[3] {
                "C2S" => {
                    let opcode = ClientOpcode::new(u32::from(opcode));
                    let decoded = decode_client_body(opcode, &body, &limits)
                        .expect("SPEC-031 C2S witness routes through public dispatcher");
                    assert!(client_variant_matches(raw_opcode, &decoded));
                    assert_eq!(decoded.opcode(), opcode);
                    assert_eq!(
                        decoded
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("typed client message encodes"),
                        body
                    );
                }
                "S2C" => {
                    let opcode = ServerOpcode::new(opcode);
                    let decoded = decode_server_body(opcode, &body, &limits, &context)
                        .expect("SPEC-031 S2C witness routes through public dispatcher");
                    assert!(server_variant_matches(opcode.value(), &decoded));
                    assert_eq!(decoded.opcode(), opcode);
                    assert_eq!(
                        decoded
                            .prepare_body(ZlibCompressionLevel::None)
                            .expect("typed server message prepares")
                            .body(),
                        body
                    );
                }
                _ => unreachable!("validated manifest direction"),
            }
        }
    }

    assert_eq!(directions.len(), 39);
}
