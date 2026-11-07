//! SPEC-068 static dispatch coverage for fixed SPEC-032 combat-log messages.

use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, SmsgMultiplePackets};
use wrath_protocol::world::framing::{ServerWorldMessage, WorldDecodeLimits, decode_server_body};
use wrath_protocol::world::messages::combat_log::{
    SmsgCombatEventFailed, SmsgCombatLogMultiple, SmsgDamageCalcLog, SmsgEnchantmentLog,
    SmsgHighestThreatUpdate, SmsgPartyKillLog, SmsgPeriodicAuraLog, SmsgSpellDamageShield,
    SmsgSpellDispelLog, SmsgSpellEnergizeLog, SmsgSpellHealLog, SmsgSpellInstakillLog,
    SmsgSpellLogExecute, SmsgSpellLogMiss, SmsgSpellNonMeleeDamageLog, SmsgSpellOrDamageImmune,
    SmsgSpellStealLog, SmsgThreatClear, SmsgThreatRemove, SmsgThreatUpdate,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::ServerOpcode;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[expect(
    clippy::expect_used,
    reason = "admitted dispatch fixtures must decode and encode through their owner codecs"
)]
fn assert_route(raw_opcode: u16, body: &[u8], expected: ServerWorldPayload) {
    let opcode = ServerOpcode::new(raw_opcode);
    let decoded = decode_server_body(
        opcode,
        body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("admitted S→C combat-log message resolves and decodes");
    assert_eq!(decoded, ServerWorldMessage::Payload(expected));
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed owner body encodes"),
        body
    );
}

#[expect(
    clippy::expect_used,
    reason = "admitted dispatch fixtures must decode and encode through their owner codecs"
)]
fn assert_routed_bodies(
    raw_opcode: u16,
    bodies: &[Vec<u8>],
    expected_variant: impl Fn(&ServerWorldPayload) -> bool,
) {
    let opcode = ServerOpcode::new(raw_opcode);
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();
    for body in bodies {
        let decoded = decode_server_body(opcode, body, &limits, &context)
            .expect("admitted S→C combat-log fixture resolves and decodes");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            assert_eq!(
                decoded.opcode(),
                opcode,
                "ordinary combat-log opcode must not decode as an envelope"
            );
            return;
        };
        assert!(
            expected_variant(payload),
            "decoded typed payload variant matches opcode"
        );
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed combat-log owner body encodes"),
            *body
        );
    }
}

#[test]
fn fixed_combat_log_opcodes_use_owner_codecs() {
    let body = fixture(include_str!("fixtures/spec_032/spell-heal-log.hex"));
    assert_route(
        SmsgSpellHealLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellHealLog(
            SmsgSpellHealLog::decode_body(&body).expect("SPEC-032 heal fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-energize-log.hex"));
    assert_route(
        SmsgSpellEnergizeLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellEnergizeLog(
            SmsgSpellEnergizeLog::decode_body(&body).expect("SPEC-032 energize fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/enchantment-log.hex"));
    assert_route(
        SmsgEnchantmentLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgEnchantmentLog(
            SmsgEnchantmentLog::decode_body(&body).expect("SPEC-032 enchantment fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/party-kill-log.hex"));
    assert_route(
        SmsgPartyKillLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgPartyKillLog(
            SmsgPartyKillLog::decode_body(&body).expect("SPEC-032 party-kill fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-damage-shield.hex"));
    assert_route(
        SmsgSpellDamageShield::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellDamageShield(
            SmsgSpellDamageShield::decode_body(&body)
                .expect("SPEC-032 damage-shield fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-instakill-log.hex"));
    assert_route(
        SmsgSpellInstakillLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellInstakillLog(
            SmsgSpellInstakillLog::decode_body(&body).expect("SPEC-032 instakill fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-or-damage-immune.hex"));
    assert_route(
        SmsgSpellOrDamageImmune::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellOrDamageImmune(
            SmsgSpellOrDamageImmune::decode_body(&body).expect("SPEC-032 immune fixture is valid"),
        ),
    );
}

#[test]
fn counted_combat_log_and_threat_opcodes_use_owner_codecs() {
    let body = fixture(include_str!("fixtures/spec_032/combat-event-failed.hex"));
    assert_route(
        SmsgCombatEventFailed::OPCODE,
        &body,
        ServerWorldPayload::SmsgCombatEventFailed(
            SmsgCombatEventFailed::decode_body(&body)
                .expect("SPEC-032 combat-event fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-dispel-log.hex"));
    assert_route(
        SmsgSpellDispelLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellDispelLog(
            SmsgSpellDispelLog::decode_body(&body).expect("SPEC-032 spell-dispel fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/spell-steal-log.hex"));
    assert_route(
        SmsgSpellStealLog::OPCODE,
        &body,
        ServerWorldPayload::SmsgSpellStealLog(
            SmsgSpellStealLog::decode_body(&body).expect("SPEC-032 spell-steal fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/threat-update.hex"));
    assert_route(
        SmsgThreatUpdate::OPCODE,
        &body,
        ServerWorldPayload::SmsgThreatUpdate(
            SmsgThreatUpdate::decode_body(&body).expect("SPEC-032 threat-update fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/highest-threat-update.hex"));
    assert_route(
        SmsgHighestThreatUpdate::OPCODE,
        &body,
        ServerWorldPayload::SmsgHighestThreatUpdate(
            SmsgHighestThreatUpdate::decode_body(&body)
                .expect("SPEC-032 highest-threat fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/threat-remove.hex"));
    assert_route(
        SmsgThreatRemove::OPCODE,
        &body,
        ServerWorldPayload::SmsgThreatRemove(
            SmsgThreatRemove::decode_body(&body).expect("SPEC-032 threat-remove fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_032/threat-clear.hex"));
    assert_route(
        SmsgThreatClear::OPCODE,
        &body,
        ServerWorldPayload::SmsgThreatClear(
            SmsgThreatClear::decode_body(&body).expect("SPEC-032 threat-clear fixture is valid"),
        ),
    );
}

#[test]
fn counted_threat_records_leave_following_compound_sibling() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-threat-update-with-logout-complete.hex"
    ));
    let threat_body = fixture(include_str!("fixtures/spec_032/threat-update.hex"));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("counted threat records leave logout-complete sibling intact");
    let expected = [
        ServerWorldPayload::SmsgThreatUpdate(
            SmsgThreatUpdate::decode_body(&threat_body)
                .expect("SPEC-032 threat-update fixture is valid"),
        ),
        ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
    ];
    assert_eq!(decoded.sequence(0), Some(expected.as_slice()));
    assert_eq!(
        decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
        body
    );
}

#[test]
fn variable_combat_log_routes_cover_all_reviewed_owner_branches() {
    let spell_miss_bodies = [
        fixture(include_str!("fixtures/spec_032/spell-log-miss-multi.hex")),
        fixture(include_str!("fixtures/spec_032/spell-log-miss-debug.hex")),
        fixture(include_str!("fixtures/spec_032/spell-log-miss-empty.hex")),
    ];
    assert_routed_bodies(SmsgSpellLogMiss::OPCODE, &spell_miss_bodies, |payload| {
        matches!(payload, ServerWorldPayload::SmsgSpellLogMiss(_))
    });

    let spell_execute_bodies = [
        fixture(include_str!("fixtures/spec_032/spell-log-execute.hex")),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-create-item2.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-native-payload-routes.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-native-guid-routes.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-empty.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-zero-targets.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-negative-count.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/spell-log-execute-negative-target-count.hex"
        )),
    ];
    assert_routed_bodies(
        SmsgSpellLogExecute::OPCODE,
        &spell_execute_bodies,
        |payload| matches!(payload, ServerWorldPayload::SmsgSpellLogExecute(_)),
    );

    let periodic_bodies = [
        fixture(include_str!("fixtures/spec_032/periodic-aura-log.hex")),
        fixture(include_str!(
            "fixtures/spec_032/periodic-aura-negative-count.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/periodic-aura-zero-count.hex"
        )),
    ];
    assert_routed_bodies(SmsgPeriodicAuraLog::OPCODE, &periodic_bodies, |payload| {
        matches!(payload, ServerWorldPayload::SmsgPeriodicAuraLog(_))
    });

    let non_melee_bodies = [
        fixture(include_str!("fixtures/spec_032/non-melee-no-extension.hex")),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-empty.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-unknown-hit-info.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-crit.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-hit.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-crit-hit.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-attack.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-crit-attack.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-hit-attack.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/non-melee-extension-all.hex"
        )),
    ];
    assert_routed_bodies(
        SmsgSpellNonMeleeDamageLog::OPCODE,
        &non_melee_bodies,
        |payload| matches!(payload, ServerWorldPayload::SmsgSpellNonMeleeDamageLog(_)),
    );

    let damage_calc_bodies = [
        fixture(include_str!("fixtures/spec_032/damage-calc-log.hex")),
        fixture(include_str!(
            "fixtures/spec_032/damage-calc-log-max-text.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/damage-calc-log-negative-count.hex"
        )),
        fixture(include_str!(
            "fixtures/spec_032/damage-calc-log-zero-count.hex"
        )),
    ];
    assert_routed_bodies(SmsgDamageCalcLog::OPCODE, &damage_calc_bodies, |payload| {
        matches!(payload, ServerWorldPayload::SmsgDamageCalcLog(_))
    });
}

#[test]
fn spell_execute_reader_leaves_following_compound_sibling() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-spell-log-execute-with-logout-complete.hex"
    ));
    let execute_body = fixture(include_str!("fixtures/spec_032/spell-log-execute.hex"));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("nested count and effect parser leaves logout-complete sibling");
    let expected = [
        ServerWorldPayload::SmsgSpellLogExecute(
            SmsgSpellLogExecute::decode_body(&execute_body)
                .expect("SPEC-032 spell-execute fixture is valid"),
        ),
        ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
    ];
    assert_eq!(decoded.sequence(0), Some(expected.as_slice()));
    assert_eq!(
        decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
        body
    );
}

#[test]
fn combat_log_multiple_opcode_uses_complete_owner_dispatch() {
    let body = fixture(include_str!("fixtures/spec_032/combat-log-multiple.hex"));
    assert_route(
        SmsgCombatLogMultiple::OPCODE,
        &body,
        ServerWorldPayload::SmsgCombatLogMultiple(
            SmsgCombatLogMultiple::decode_body(&body)
                .expect("SPEC-032 combat-log-multiple fixture is valid"),
        ),
    );
}

#[test]
fn compound_combat_log_multiple_body_leaves_logout_sibling() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-combat-log-multiple-with-logout-complete.hex"
    ));
    let batch_body = fixture(include_str!("fixtures/spec_032/combat-log-multiple.hex"));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("nested combat-log payloads leave logout-complete sibling intact");
    let expected = [
        ServerWorldPayload::SmsgCombatLogMultiple(
            SmsgCombatLogMultiple::decode_body(&batch_body)
                .expect("SPEC-032 combat-log-multiple fixture is valid"),
        ),
        ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
    ];
    assert_eq!(decoded.sequence(0), Some(expected.as_slice()));
    assert_eq!(
        decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
        body
    );
}

#[test]
fn compound_fixed_combat_log_body_leaves_logout_sibling() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-spell-heal-log-with-logout-complete.hex"
    ));
    let heal_body = fixture(include_str!("fixtures/spec_032/spell-heal-log.hex"));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("fixed combat-log reader leaves following logout-complete child");
    let expected = [
        ServerWorldPayload::SmsgSpellHealLog(
            SmsgSpellHealLog::decode_body(&heal_body).expect("SPEC-032 heal fixture is valid"),
        ),
        ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
    ];
    assert_eq!(decoded.sequence(0), Some(expected.as_slice()));
    assert_eq!(
        decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
        body
    );
}

proptest! {
    #[test]
    fn arbitrary_fixed_combat_log_dispatch_bodies_remain_typed(
        body in collection::vec(proptest::arbitrary::any::<u8>(), 0..96)
    ) {
        let context = server_context();
        let limits = WorldDecodeLimits::new(1024);
        for raw_opcode in [
            SmsgSpellHealLog::OPCODE,
            SmsgSpellEnergizeLog::OPCODE,
            SmsgEnchantmentLog::OPCODE,
            SmsgPartyKillLog::OPCODE,
            SmsgSpellDamageShield::OPCODE,
            SmsgSpellInstakillLog::OPCODE,
            SmsgSpellOrDamageImmune::OPCODE,
            SmsgCombatEventFailed::OPCODE,
            SmsgSpellDispelLog::OPCODE,
            SmsgSpellStealLog::OPCODE,
            SmsgHighestThreatUpdate::OPCODE,
            SmsgThreatUpdate::OPCODE,
            SmsgThreatRemove::OPCODE,
            SmsgThreatClear::OPCODE,
            SmsgSpellLogMiss::OPCODE,
            SmsgSpellLogExecute::OPCODE,
            SmsgPeriodicAuraLog::OPCODE,
            SmsgSpellNonMeleeDamageLog::OPCODE,
            SmsgDamageCalcLog::OPCODE,
            SmsgCombatLogMultiple::OPCODE,
        ] {
            let opcode = ServerOpcode::new(raw_opcode);
            if let Ok(message) = decode_server_body(opcode, &body, &limits, &context) {
                prop_assert_eq!(message.opcode(), opcode);
                prop_assert!(message.clone().encode_body(ZlibCompressionLevel::None).is_ok());
            }
        }
    }
}
