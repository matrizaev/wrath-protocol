//! Manifest-driven SPEC-028 combat-control and duel dispatch witnesses.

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
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

const CASES: [Case; 24] = [
    Case {
        opcode: 0x013C,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAiReaction",
        variant: "SmsgAiReaction",
        fixture_id: "S028-013C-SC-AI-REACTION-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/ai_reaction.hex",
        body: include_str!("fixtures/spec_028/ai_reaction.hex"),
    },
    Case {
        opcode: 0x0141,
        direction: "C2S",
        module: "attack",
        payload: "CmsgAttackSwing",
        variant: "AttackSwing",
        fixture_id: "S028-0141-CS-ATTACK-SWING-FULL-GUID-READ",
        fixture_path: "tests/fixtures/spec_028/attack_swing.hex",
        body: include_str!("fixtures/spec_028/attack_swing.hex"),
    },
    Case {
        opcode: 0x0142,
        direction: "C2S",
        module: "attack",
        payload: "CmsgAttackStop",
        variant: "AttackStop",
        fixture_id: "S028-0142-CS-ATTACK-STOP-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/attack_stop_request.hex",
        body: include_str!("fixtures/spec_028/attack_stop_request.hex"),
    },
    Case {
        opcode: 0x0143,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackStart",
        variant: "SmsgAttackStart",
        fixture_id: "S028-0143-SC-ATTACK-START-DISTINCT-GUIDS-READ",
        fixture_path: "tests/fixtures/spec_028/attack_start.hex",
        body: include_str!("fixtures/spec_028/attack_start.hex"),
    },
    Case {
        opcode: 0x0144,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackStop",
        variant: "SmsgAttackStop",
        fixture_id: "S028-0144-SC-ATTACK-STOP-PACKED-GUIDS-READ",
        fixture_path: "tests/fixtures/spec_028/attack_stop.hex",
        body: include_str!("fixtures/spec_028/attack_stop.hex"),
    },
    Case {
        opcode: 0x0145,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackSwingNotInRange",
        variant: "SmsgAttackSwingNotInRange",
        fixture_id: "S028-0145-SC-NOT-IN-RANGE-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/attack_notinrange.hex",
        body: include_str!("fixtures/spec_028/attack_notinrange.hex"),
    },
    Case {
        opcode: 0x0146,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackSwingBadFacing",
        variant: "SmsgAttackSwingBadFacing",
        fixture_id: "S028-0146-SC-BAD-FACING-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/attack_badfacing.hex",
        body: include_str!("fixtures/spec_028/attack_badfacing.hex"),
    },
    Case {
        opcode: 0x0148,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackSwingDeadTarget",
        variant: "SmsgAttackSwingDeadTarget",
        fixture_id: "S028-0148-SC-DEAD-TARGET-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/attack_deadtarget.hex",
        body: include_str!("fixtures/spec_028/attack_deadtarget.hex"),
    },
    Case {
        opcode: 0x0149,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackSwingCantAttack",
        variant: "SmsgAttackSwingCantAttack",
        fixture_id: "S028-0149-SC-CANT-ATTACK-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/attack_cantattack.hex",
        body: include_str!("fixtures/spec_028/attack_cantattack.hex"),
    },
    Case {
        opcode: 0x014A,
        direction: "S2C",
        module: "attack",
        payload: "SmsgAttackerStateUpdate",
        variant: "SmsgAttackerStateUpdate",
        fixture_id: "S028-014A-SC-ATTACKER-STATE-BASE-READ",
        fixture_path: "tests/fixtures/spec_028/attacker_state_base.hex",
        body: include_str!("fixtures/spec_028/attacker_state_base.hex"),
    },
    Case {
        opcode: 0x014E,
        direction: "S2C",
        module: "attack",
        payload: "SmsgCancelCombat",
        variant: "SmsgCancelCombat",
        fixture_id: "S028-014E-SC-CANCEL-COMBAT-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/cancel_combat.hex",
        body: include_str!("fixtures/spec_028/cancel_combat.hex"),
    },
    Case {
        opcode: 0x0167,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelRequested",
        variant: "SmsgDuelRequested",
        fixture_id: "S028-0167-SC-DUEL-REQUESTED-DISTINCT-GUIDS-READ",
        fixture_path: "tests/fixtures/spec_028/duel_requested.hex",
        body: include_str!("fixtures/spec_028/duel_requested.hex"),
    },
    Case {
        opcode: 0x0168,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelOutOfBounds",
        variant: "SmsgDuelOutOfBounds",
        fixture_id: "S028-0168-SC-DUEL-OUT-OF-BOUNDS-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/duel_outofbounds.hex",
        body: include_str!("fixtures/spec_028/duel_outofbounds.hex"),
    },
    Case {
        opcode: 0x0169,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelInBounds",
        variant: "SmsgDuelInBounds",
        fixture_id: "S028-0169-SC-DUEL-IN-BOUNDS-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/duel_inbounds.hex",
        body: include_str!("fixtures/spec_028/duel_inbounds.hex"),
    },
    Case {
        opcode: 0x016A,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelComplete",
        variant: "SmsgDuelComplete",
        fixture_id: "S028-016A-SC-DUEL-COMPLETE-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/duel_complete.hex",
        body: include_str!("fixtures/spec_028/duel_complete.hex"),
    },
    Case {
        opcode: 0x016B,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelWinner",
        variant: "SmsgDuelWinner",
        fixture_id: "S028-016B-SC-DUEL-WINNER-RAW-NAMES-READ",
        fixture_path: "tests/fixtures/spec_028/duel_winner.hex",
        body: include_str!("fixtures/spec_028/duel_winner.hex"),
    },
    Case {
        opcode: 0x016C,
        direction: "C2S",
        module: "duel",
        payload: "CmsgDuelAccepted",
        variant: "DuelAccepted",
        fixture_id: "S028-016C-CS-DUEL-ACCEPTED-FULL-GUID-READ",
        fixture_path: "tests/fixtures/spec_028/duel_accepted.hex",
        body: include_str!("fixtures/spec_028/duel_accepted.hex"),
    },
    Case {
        opcode: 0x016D,
        direction: "C2S",
        module: "duel",
        payload: "CmsgDuelCancelled",
        variant: "DuelCancelled",
        fixture_id: "S028-016D-CS-DUEL-CANCELLED-FULL-GUID-READ",
        fixture_path: "tests/fixtures/spec_028/duel_cancelled.hex",
        body: include_str!("fixtures/spec_028/duel_cancelled.hex"),
    },
    Case {
        opcode: 0x01FC,
        direction: "S2C",
        module: "combat_log",
        payload: "SmsgEnvironmentalDamageLog",
        variant: "SmsgEnvironmentalDamageLog",
        fixture_id: "S028-01FC-SC-ENVIRONMENTAL-DAMAGE-PACKED-GUID-READ",
        fixture_path: "tests/fixtures/spec_028/environmental_damage.hex",
        body: include_str!("fixtures/spec_028/environmental_damage.hex"),
    },
    Case {
        opcode: 0x0254,
        direction: "S2C",
        module: "combat_log",
        payload: "SmsgZoneUnderAttack",
        variant: "SmsgZoneUnderAttack",
        fixture_id: "S028-0254-SC-ZONE-UNDER-ATTACK-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/zone_under_attack.hex",
        body: include_str!("fixtures/spec_028/zone_under_attack.hex"),
    },
    Case {
        opcode: 0x0260,
        direction: "S2C",
        module: "combat_log",
        payload: "SmsgProcResist",
        variant: "SmsgProcResist",
        fixture_id: "S028-0260-SC-PROC-RESIST-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/proc_resist.hex",
        body: include_str!("fixtures/spec_028/proc_resist.hex"),
    },
    Case {
        opcode: 0x0298,
        direction: "S2C",
        module: "combat_log",
        payload: "SmsgResetRangedCombatTimer",
        variant: "SmsgResetRangedCombatTimer",
        fixture_id: "S028-0298-SC-RESET-RANGED-TIMER-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/reset_ranged_timer.hex",
        body: include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
    },
    Case {
        opcode: 0x02B7,
        direction: "S2C",
        module: "duel",
        payload: "SmsgDuelCountdown",
        variant: "SmsgDuelCountdown",
        fixture_id: "S028-02B7-SC-DUEL-COUNTDOWN-RAW-READ",
        fixture_path: "tests/fixtures/spec_028/duel_countdown.hex",
        body: include_str!("fixtures/spec_028/duel_countdown.hex"),
    },
    Case {
        opcode: 0x02BD,
        direction: "S2C",
        module: "combat_log",
        payload: "SmsgDurabilityDamageDeath",
        variant: "SmsgDurabilityDamageDeath",
        fixture_id: "S028-02BD-SC-DURABILITY-DEATH-EMPTY-READ",
        fixture_path: "tests/fixtures/spec_028/durability_damage_death.hex",
        body: include_str!("fixtures/spec_028/durability_damage_death.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_028_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::combat_control::{}::{}",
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
                    && row[2] == expected_opcode
                    && row[3] == case.direction
                    && row[6] == "SPEC-028"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-028 {expected_opcode}");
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
    assert_eq!(CASES.len(), 24);
}
