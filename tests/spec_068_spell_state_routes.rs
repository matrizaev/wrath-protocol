//! SPEC-068 static dispatch coverage for SPEC-031 client spell-state messages.

use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::spell_state::{
    CmsgCancelAura, CmsgCancelAutoRepeatSpell, CmsgCancelGrowthAura, CmsgCancelTempEnchantment,
    CmsgFarSight, CmsgGetMirrorimageData, CmsgSummonResponse, CmsgTotemDestroyed, SmsgAddRunePower,
    SmsgAuraUpdate, SmsgBreakTarget, SmsgCancelAutoRepeat, SmsgClearCooldown,
    SmsgClearFarSightImmediate, SmsgClearTarget, SmsgConvertRune, SmsgCooldownEvent,
    SmsgFeignDeathResisted, SmsgFishEscaped, SmsgFishNotHooked, SmsgHealthUpdate,
    SmsgMirrorimageData, SmsgModifyCooldown, SmsgPauseMirrorTimer, SmsgPlaySpellImpact,
    SmsgPlaySpellVisual, SmsgPlayerSkinned, SmsgPowerUpdate, SmsgResyncRunes,
    SmsgSetFlatSpellModifier, SmsgSetPctSpellModifier, SmsgSpellBreakLog, SmsgStartMirrorTimer,
    SmsgStopMirrorTimer, SmsgSummonRequest, SmsgTotemCreated, SmsgUpdateComboPoints,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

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

fn body_fixture(id: &str) -> Vec<u8> {
    let body = include_str!("fixtures/spec_031/messages.hex")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let (fixture_id, bytes) = line.split_once('|')?;
            (fixture_id == id).then_some(bytes)
        });
    assert!(body.is_some(), "named SPEC-031 body fixture exists: {id}");
    fixture(body.unwrap_or_default())
}

fn assert_server_route(raw_opcode: u16, fixture_id: &str, expected: ServerWorldPayload) {
    let body = body_fixture(fixture_id);
    assert_server_body_route(raw_opcode, &body, expected);
}

#[expect(
    clippy::expect_used,
    reason = "admitted dispatch fixtures must decode and encode through their owner codecs"
)]
fn assert_server_body_route(raw_opcode: u16, body: &[u8], expected: ServerWorldPayload) {
    let opcode = ServerOpcode::new(raw_opcode);
    let decoded = decode_server_body(
        opcode,
        body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("admitted S→C spell-state message resolves and decodes");
    assert_eq!(decoded, ServerWorldMessage::Payload(expected));
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed owner body encodes"),
        body
    );
}

#[test]
fn common_client_spell_state_opcodes_use_owner_codecs() {
    let cases = [
        (
            CmsgCancelAura::OPCODE,
            "S031-0136-CS-BASE-READ",
            ClientWorldMessage::CancelAura(
                CmsgCancelAura::decode_body(&body_fixture("S031-0136-CS-BASE-READ"))
                    .expect("SPEC-031 cancel-aura fixture is valid"),
            ),
        ),
        (
            CmsgCancelAutoRepeatSpell::OPCODE,
            "S031-026D-CS-EMPTY-READ",
            ClientWorldMessage::CancelAutoRepeatSpell(
                CmsgCancelAutoRepeatSpell::decode_body(&body_fixture("S031-026D-CS-EMPTY-READ"))
                    .expect("SPEC-031 cancel-auto-repeat fixture is valid"),
            ),
        ),
        (
            CmsgFarSight::OPCODE,
            "S031-027A-CS-REMOVE-READ",
            ClientWorldMessage::FarSight(
                CmsgFarSight::decode_body(&body_fixture("S031-027A-CS-REMOVE-READ"))
                    .expect("SPEC-031 far-sight remove fixture is valid"),
            ),
        ),
        (
            CmsgFarSight::OPCODE,
            "S031-027A-CS-ADD-READ",
            ClientWorldMessage::FarSight(
                CmsgFarSight::decode_body(&body_fixture("S031-027A-CS-ADD-READ"))
                    .expect("SPEC-031 far-sight add fixture is valid"),
            ),
        ),
        (
            CmsgFarSight::OPCODE,
            "S031-027A-CS-UNKNOWN-READ",
            ClientWorldMessage::FarSight(
                CmsgFarSight::decode_body(&body_fixture("S031-027A-CS-UNKNOWN-READ"))
                    .expect("SPEC-031 far-sight raw-selector fixture is valid"),
            ),
        ),
        (
            CmsgCancelGrowthAura::OPCODE,
            "S031-029B-CS-EMPTY-READ",
            ClientWorldMessage::CancelGrowthAura(
                CmsgCancelGrowthAura::decode_body(&body_fixture("S031-029B-CS-EMPTY-READ"))
                    .expect("SPEC-031 cancel-growth fixture is valid"),
            ),
        ),
        (
            CmsgSummonResponse::OPCODE,
            "S031-02AC-CS-BASE-READ",
            ClientWorldMessage::SummonResponse(
                CmsgSummonResponse::decode_body(&body_fixture("S031-02AC-CS-BASE-READ"))
                    .expect("SPEC-031 summon-response fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);

    for (raw_opcode, fixture_id, expected) in cases {
        let body = body_fixture(fixture_id);
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("admitted C→S spell-state message resolves and decodes");
        assert_eq!(decoded, expected);
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn remaining_client_spell_state_opcodes_use_owner_codecs() {
    let cases = [
        (
            CmsgCancelTempEnchantment::OPCODE,
            "S031-0379-CS-BASE-READ",
            ClientWorldMessage::CancelTempEnchantment(
                CmsgCancelTempEnchantment::decode_body(&body_fixture("S031-0379-CS-BASE-READ"))
                    .expect("SPEC-031 cancel-temp-enchantment fixture is valid"),
            ),
        ),
        (
            CmsgGetMirrorimageData::OPCODE,
            "S031-0401-CS-BASE-READ",
            ClientWorldMessage::GetMirrorimageData(
                CmsgGetMirrorimageData::decode_body(&body_fixture("S031-0401-CS-BASE-READ"))
                    .expect("SPEC-031 mirrorimage-data request fixture is valid"),
            ),
        ),
        (
            CmsgTotemDestroyed::OPCODE,
            "S031-0414-CS-BASE-READ",
            ClientWorldMessage::TotemDestroyed(
                CmsgTotemDestroyed::decode_body(&body_fixture("S031-0414-CS-BASE-READ"))
                    .expect("SPEC-031 totem-destroyed fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);

    for (raw_opcode, fixture_id, expected) in cases {
        let body = body_fixture(fixture_id);
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("admitted C→S spell-state message resolves and decodes");
        assert_eq!(decoded, expected);
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn fixed_server_spell_state_opcodes_use_owner_codecs() {
    assert_server_route(
        SmsgStartMirrorTimer::OPCODE,
        "S031-01D9-SC-BASE-READ",
        ServerWorldPayload::SmsgStartMirrorTimer(
            SmsgStartMirrorTimer::decode_body(&body_fixture("S031-01D9-SC-BASE-READ"))
                .expect("SPEC-031 start-mirror-timer fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgClearCooldown::OPCODE,
        "S031-01DE-SC-BASE-READ",
        ServerWorldPayload::SmsgClearCooldown(
            SmsgClearCooldown::decode_body(&body_fixture("S031-01DE-SC-BASE-READ"))
                .expect("SPEC-031 clear-cooldown fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgCancelAutoRepeat::OPCODE,
        "S031-029C-SC-BASE-READ",
        ServerWorldPayload::SmsgCancelAutoRepeat(
            SmsgCancelAutoRepeat::decode_body(&body_fixture("S031-029C-SC-BASE-READ"))
                .expect("SPEC-031 cancel-auto-repeat fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgSummonRequest::OPCODE,
        "S031-02AB-SC-BASE-READ",
        ServerWorldPayload::SmsgSummonRequest(
            SmsgSummonRequest::decode_body(&body_fixture("S031-02AB-SC-BASE-READ"))
                .expect("SPEC-031 summon-request fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgFeignDeathResisted::OPCODE,
        "S031-02B4-SC-EMPTY-READ",
        ServerWorldPayload::SmsgFeignDeathResisted(
            SmsgFeignDeathResisted::decode_body(&body_fixture("S031-02B4-SC-EMPTY-READ"))
                .expect("SPEC-031 feign-death fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgPlayerSkinned::OPCODE,
        "S031-02BC-SC-BASE-READ",
        ServerWorldPayload::SmsgPlayerSkinned(
            SmsgPlayerSkinned::decode_body(&body_fixture("S031-02BC-SC-BASE-READ"))
                .expect("SPEC-031 player-skinned fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgUpdateComboPoints::OPCODE,
        "S031-039D-SC-BASE-READ",
        ServerWorldPayload::SmsgUpdateComboPoints(
            SmsgUpdateComboPoints::decode_body(&body_fixture("S031-039D-SC-BASE-READ"))
                .expect("SPEC-031 combo-points fixture is valid"),
        ),
    );
    let clear_target_body = fixture(include_str!("fixtures/spec_031/clear-target.hex"));
    assert_server_body_route(
        SmsgClearTarget::OPCODE,
        &clear_target_body,
        ServerWorldPayload::SmsgClearTarget(
            SmsgClearTarget::decode_body(&clear_target_body)
                .expect("SPEC-031 clear-target fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgMirrorimageData::OPCODE,
        "S031-0402-SC-BASE-READ",
        ServerWorldPayload::SmsgMirrorimageData(
            SmsgMirrorimageData::decode_body(&body_fixture("S031-0402-SC-BASE-READ"))
                .expect("SPEC-031 mirrorimage-data fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgTotemCreated::OPCODE,
        "S031-0413-SC-BASE-READ",
        ServerWorldPayload::SmsgTotemCreated(
            SmsgTotemCreated::decode_body(&body_fixture("S031-0413-SC-BASE-READ"))
                .expect("SPEC-031 totem-created fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgHealthUpdate::OPCODE,
        "S031-047F-SC-BASE-READ",
        ServerWorldPayload::SmsgHealthUpdate(
            SmsgHealthUpdate::decode_body(&body_fixture("S031-047F-SC-BASE-READ"))
                .expect("SPEC-031 health-update fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgPowerUpdate::OPCODE,
        "S031-0480-SC-BASE-READ",
        ServerWorldPayload::SmsgPowerUpdate(
            SmsgPowerUpdate::decode_body(&body_fixture("S031-0480-SC-BASE-READ"))
                .expect("SPEC-031 power-update fixture is valid"),
        ),
    );
}

#[test]
fn rune_and_aura_server_spell_state_opcodes_use_owner_codecs() {
    assert_server_route(
        SmsgConvertRune::OPCODE,
        "S031-0486-SC-BASE-READ",
        ServerWorldPayload::SmsgConvertRune(
            SmsgConvertRune::decode_body(&body_fixture("S031-0486-SC-BASE-READ"))
                .expect("SPEC-031 convert-rune fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgResyncRunes::OPCODE,
        "S031-0487-SC-BASE-READ",
        ServerWorldPayload::SmsgResyncRunes(
            SmsgResyncRunes::decode_body(&body_fixture("S031-0487-SC-BASE-READ"))
                .expect("SPEC-031 resync-runes fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgAddRunePower::OPCODE,
        "S031-0488-SC-BASE-READ",
        ServerWorldPayload::SmsgAddRunePower(
            SmsgAddRunePower::decode_body(&body_fixture("S031-0488-SC-BASE-READ"))
                .expect("SPEC-031 add-rune-power fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgModifyCooldown::OPCODE,
        "S031-0491-SC-BASE-READ",
        ServerWorldPayload::SmsgModifyCooldown(
            SmsgModifyCooldown::decode_body(&body_fixture("S031-0491-SC-BASE-READ"))
                .expect("SPEC-031 modify-cooldown fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgAuraUpdate::OPCODE,
        "S031-0496-SC-REMOVED-READ",
        ServerWorldPayload::SmsgAuraUpdate(
            SmsgAuraUpdate::decode_body(&body_fixture("S031-0496-SC-REMOVED-READ"))
                .expect("SPEC-031 single-aura removal fixture is valid"),
        ),
    );
    assert_server_route(
        SmsgAuraUpdate::OPCODE,
        "S031-0496-SC-ACTIVE-READ",
        ServerWorldPayload::SmsgAuraUpdate(
            SmsgAuraUpdate::decode_body(&body_fixture("S031-0496-SC-ACTIVE-READ"))
                .expect("SPEC-031 single-aura active fixture is valid"),
        ),
    );
}

#[test]
fn spell_break_log_server_opcode_uses_owner_codec() {
    assert_server_route(
        SmsgSpellBreakLog::OPCODE,
        "S031-014F-SC-BASE-READ",
        ServerWorldPayload::SmsgSpellBreakLog(
            SmsgSpellBreakLog::decode_body(&body_fixture("S031-014F-SC-BASE-READ"))
                .expect("SPEC-031 spell-break-log fixture is valid"),
        ),
    );
}

#[test]
fn compact_server_spell_state_opcodes_use_owner_codecs() {
    let cases = [
        (
            SmsgCooldownEvent::OPCODE,
            "S031-0135-SC-BASE-READ",
            ServerWorldPayload::SmsgCooldownEvent(
                SmsgCooldownEvent::decode_body(&body_fixture("S031-0135-SC-BASE-READ"))
                    .expect("SPEC-031 cooldown-event fixture is valid"),
            ),
        ),
        (
            SmsgBreakTarget::OPCODE,
            "S031-0152-SC-BASE-READ",
            ServerWorldPayload::SmsgBreakTarget(
                SmsgBreakTarget::decode_body(&body_fixture("S031-0152-SC-BASE-READ"))
                    .expect("SPEC-031 break-target fixture is valid"),
            ),
        ),
        (
            SmsgFishNotHooked::OPCODE,
            "S031-01C8-SC-EMPTY-READ",
            ServerWorldPayload::SmsgFishNotHooked(
                SmsgFishNotHooked::decode_body(&body_fixture("S031-01C8-SC-EMPTY-READ"))
                    .expect("SPEC-031 fish-not-hooked fixture is valid"),
            ),
        ),
        (
            SmsgFishEscaped::OPCODE,
            "S031-01C9-SC-EMPTY-READ",
            ServerWorldPayload::SmsgFishEscaped(
                SmsgFishEscaped::decode_body(&body_fixture("S031-01C9-SC-EMPTY-READ"))
                    .expect("SPEC-031 fish-escaped fixture is valid"),
            ),
        ),
        (
            SmsgPauseMirrorTimer::OPCODE,
            "S031-01DA-SC-BASE-READ",
            ServerWorldPayload::SmsgPauseMirrorTimer(
                SmsgPauseMirrorTimer::decode_body(&body_fixture("S031-01DA-SC-BASE-READ"))
                    .expect("SPEC-031 pause-mirror-timer fixture is valid"),
            ),
        ),
        (
            SmsgStopMirrorTimer::OPCODE,
            "S031-01DB-SC-BASE-READ",
            ServerWorldPayload::SmsgStopMirrorTimer(
                SmsgStopMirrorTimer::decode_body(&body_fixture("S031-01DB-SC-BASE-READ"))
                    .expect("SPEC-031 stop-mirror-timer fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();

    for (raw_opcode, fixture_id, expected) in cases {
        let body = body_fixture(fixture_id);
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted S→C spell-state message resolves and decodes");
        assert_eq!(decoded, ServerWorldMessage::Payload(expected));
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn other_server_spell_state_opcodes_use_owner_codecs() {
    let cases = [
        (
            SmsgClearFarSightImmediate::OPCODE,
            "S031-020D-SC-EMPTY-READ",
            ServerWorldPayload::SmsgClearFarSightImmediate(
                SmsgClearFarSightImmediate::decode_body(&body_fixture("S031-020D-SC-EMPTY-READ"))
                    .expect("SPEC-031 clear-far-sight fixture is valid"),
            ),
        ),
        (
            SmsgPlaySpellVisual::OPCODE,
            "S031-01F3-SC-BASE-READ",
            ServerWorldPayload::SmsgPlaySpellVisual(
                SmsgPlaySpellVisual::decode_body(&body_fixture("S031-01F3-SC-BASE-READ"))
                    .expect("SPEC-031 play-spell-visual fixture is valid"),
            ),
        ),
        (
            SmsgPlaySpellImpact::OPCODE,
            "S031-01F7-SC-BASE-READ",
            ServerWorldPayload::SmsgPlaySpellImpact(
                SmsgPlaySpellImpact::decode_body(&body_fixture("S031-01F7-SC-BASE-READ"))
                    .expect("SPEC-031 play-spell-impact fixture is valid"),
            ),
        ),
        (
            SmsgSetFlatSpellModifier::OPCODE,
            "S031-0266-SC-BASE-READ",
            ServerWorldPayload::SmsgSetFlatSpellModifier(
                SmsgSetFlatSpellModifier::decode_body(&body_fixture("S031-0266-SC-BASE-READ"))
                    .expect("SPEC-031 flat-modifier fixture is valid"),
            ),
        ),
        (
            SmsgSetPctSpellModifier::OPCODE,
            "S031-0267-SC-BASE-READ",
            ServerWorldPayload::SmsgSetPctSpellModifier(
                SmsgSetPctSpellModifier::decode_body(&body_fixture("S031-0267-SC-BASE-READ"))
                    .expect("SPEC-031 percent-modifier fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();

    for (raw_opcode, fixture_id, expected) in cases {
        let body = body_fixture(fixture_id);
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted S→C spell-state message resolves and decodes");
        assert_eq!(decoded, ServerWorldMessage::Payload(expected));
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn count_bounded_spell_state_records_leave_following_siblings() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-spell-state-counted-siblings.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("counted spell records preserve following compound siblings");
    let expected = [
        ServerWorldPayload::SmsgSpellBreakLog(
            SmsgSpellBreakLog::decode_body(&body_fixture("S031-014F-SC-BASE-READ"))
                .expect("SPEC-031 spell-break-log fixture is valid"),
        ),
        ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
        ServerWorldPayload::SmsgResyncRunes(
            SmsgResyncRunes::decode_body(&body_fixture("S031-0487-SC-BASE-READ"))
                .expect("SPEC-031 resync-runes fixture is valid"),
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
fn compound_fixed_spell_state_records_leave_following_siblings() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-spell-state-fixed-siblings.hex"
    ));
    let context = server_context();
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &context,
    )
    .expect("fixed modifier, packed GUID, empty message, and logout remain siblings");
    let expected = [
        ServerWorldPayload::SmsgSetFlatSpellModifier(
            SmsgSetFlatSpellModifier::decode_body(&body_fixture("S031-0266-SC-BASE-READ"))
                .expect("SPEC-031 flat-modifier fixture is valid"),
        ),
        ServerWorldPayload::SmsgBreakTarget(
            SmsgBreakTarget::decode_body(&body_fixture("S031-0152-SC-BASE-READ"))
                .expect("SPEC-031 break-target fixture is valid"),
        ),
        ServerWorldPayload::SmsgFishNotHooked(SmsgFishNotHooked::new()),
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
    fn arbitrary_server_spell_state_dispatch_bodies_remain_typed(
        body in collection::vec(proptest::arbitrary::any::<u8>(), 0..128)
    ) {
        let limits = WorldDecodeLimits::new(1024);
        let context = server_context();
        for raw_opcode in [
            SmsgCooldownEvent::OPCODE,
            SmsgBreakTarget::OPCODE,
            SmsgFishNotHooked::OPCODE,
            SmsgFishEscaped::OPCODE,
            SmsgPauseMirrorTimer::OPCODE,
            SmsgStopMirrorTimer::OPCODE,
            SmsgClearFarSightImmediate::OPCODE,
            SmsgPlaySpellVisual::OPCODE,
            SmsgPlaySpellImpact::OPCODE,
            SmsgSetFlatSpellModifier::OPCODE,
            SmsgSetPctSpellModifier::OPCODE,
            SmsgSpellBreakLog::OPCODE,
            SmsgStartMirrorTimer::OPCODE,
            SmsgClearCooldown::OPCODE,
            SmsgCancelAutoRepeat::OPCODE,
            SmsgSummonRequest::OPCODE,
            SmsgFeignDeathResisted::OPCODE,
            SmsgPlayerSkinned::OPCODE,
            SmsgUpdateComboPoints::OPCODE,
            SmsgClearTarget::OPCODE,
            SmsgMirrorimageData::OPCODE,
            SmsgTotemCreated::OPCODE,
            SmsgHealthUpdate::OPCODE,
            SmsgPowerUpdate::OPCODE,
            SmsgConvertRune::OPCODE,
            SmsgResyncRunes::OPCODE,
            SmsgAddRunePower::OPCODE,
            SmsgModifyCooldown::OPCODE,
            SmsgAuraUpdate::OPCODE,
        ] {
            let opcode = ServerOpcode::new(raw_opcode);
            if let Ok(message) = decode_server_body(opcode, &body, &limits, &context) {
                prop_assert_eq!(message.opcode(), opcode);
                prop_assert!(message.clone().encode_body(ZlibCompressionLevel::None).is_ok());
            }
        }
    }
}

proptest! {
    #[test]
    fn arbitrary_client_spell_state_dispatch_bodies_remain_typed(
        body in collection::vec(proptest::arbitrary::any::<u8>(), 0..128)
    ) {
        let limits = WorldDecodeLimits::new(1024);
        for raw_opcode in [
            CmsgCancelAura::OPCODE,
            CmsgCancelAutoRepeatSpell::OPCODE,
            CmsgFarSight::OPCODE,
            CmsgCancelGrowthAura::OPCODE,
            CmsgSummonResponse::OPCODE,
            CmsgCancelTempEnchantment::OPCODE,
            CmsgGetMirrorimageData::OPCODE,
            CmsgTotemDestroyed::OPCODE,
        ] {
            let opcode = ClientOpcode::new(raw_opcode);
            if let Ok(message) = decode_client_body(opcode, &body, &limits) {
                prop_assert_eq!(message.opcode(), opcode);
                prop_assert!(message.clone().encode_body(ZlibCompressionLevel::None).is_ok());
            }
        }
    }
}
