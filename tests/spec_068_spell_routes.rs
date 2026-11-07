//! SPEC-068 static dispatch coverage for SPEC-030 spell messages.

use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::spell_cast::{
    CmsgCancelCast, CmsgCancelChanneling, CmsgCastSpell, CmsgPetCastSpell, CmsgSpellClick,
    CmsgUpdateMissileTrajectory, CmsgUpdateProjectilePosition, SmsgChannelStart, SmsgChannelUpdate,
    SmsgNotifyDestLocSpellCast, SmsgResumeCastBar, SmsgSetProjectilePosition, SmsgSpellDelayed,
    SmsgSpellFailedOther, SmsgSpellFailure, SmsgSpellGo, SmsgSpellStart,
    SmsgSpellUpdateChainTargets,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in owner fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn empty_server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[test]
fn client_spell_opcodes_use_spec_030_owner_codecs() {
    let cases = [
        (
            CmsgCastSpell::OPCODE,
            fixture(include_str!(
                "fixtures/spec_030/cast-spell-no-trajectory.hex"
            )),
            ClientWorldMessage::CastSpell(
                CmsgCastSpell::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/cast-spell-no-trajectory.hex"
                )))
                .expect("SPEC-030 cast-spell fixture is valid"),
            ),
        ),
        (
            CmsgCancelCast::OPCODE,
            fixture(include_str!("fixtures/spec_030/cancel-cast.hex")),
            ClientWorldMessage::CancelCast(
                CmsgCancelCast::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/cancel-cast.hex"
                )))
                .expect("SPEC-030 cancel-cast fixture is valid"),
            ),
        ),
        (
            CmsgCancelChanneling::OPCODE,
            fixture(include_str!("fixtures/spec_030/cancel-channeling.hex")),
            ClientWorldMessage::CancelChanneling(
                CmsgCancelChanneling::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/cancel-channeling.hex"
                )))
                .expect("SPEC-030 cancel-channeling fixture is valid"),
            ),
        ),
        (
            CmsgPetCastSpell::OPCODE,
            fixture(include_str!("fixtures/spec_030/pet-cast-request.hex")),
            ClientWorldMessage::PetCastSpell(
                CmsgPetCastSpell::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/pet-cast-request.hex"
                )))
                .expect("SPEC-030 pet-cast fixture is valid"),
            ),
        ),
        (
            CmsgSpellClick::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-click.hex")),
            ClientWorldMessage::SpellClick(
                CmsgSpellClick::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-click.hex"
                )))
                .expect("SPEC-030 spell-click fixture is valid"),
            ),
        ),
        (
            CmsgUpdateMissileTrajectory::OPCODE,
            fixture(include_str!("fixtures/spec_030/missile-trajectory.hex")),
            ClientWorldMessage::UpdateMissileTrajectory(
                CmsgUpdateMissileTrajectory::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/missile-trajectory.hex"
                )))
                .expect("SPEC-030 missile-trajectory fixture is valid"),
            ),
        ),
        (
            CmsgUpdateProjectilePosition::OPCODE,
            fixture(include_str!(
                "fixtures/spec_030/projectile-position-client.hex"
            )),
            ClientWorldMessage::UpdateProjectilePosition(
                CmsgUpdateProjectilePosition::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/projectile-position-client.hex"
                )))
                .expect("SPEC-030 client projectile-position fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);

    for (raw_opcode, body, expected) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("admitted C→S spell message resolves and decodes");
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
fn server_compact_spell_opcodes_use_spec_030_owner_codecs() {
    let cases = [
        (
            SmsgSpellFailure::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-failure.hex")),
            ServerWorldPayload::SmsgSpellFailure(
                SmsgSpellFailure::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-failure.hex"
                )))
                .expect("SPEC-030 spell-failure fixture is valid"),
            ),
        ),
        (
            SmsgChannelStart::OPCODE,
            fixture(include_str!("fixtures/spec_030/channel-start.hex")),
            ServerWorldPayload::SmsgChannelStart(
                SmsgChannelStart::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/channel-start.hex"
                )))
                .expect("SPEC-030 channel-start fixture is valid"),
            ),
        ),
        (
            SmsgChannelUpdate::OPCODE,
            fixture(include_str!("fixtures/spec_030/channel-update.hex")),
            ServerWorldPayload::SmsgChannelUpdate(
                SmsgChannelUpdate::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/channel-update.hex"
                )))
                .expect("SPEC-030 channel-update fixture is valid"),
            ),
        ),
        (
            SmsgResumeCastBar::OPCODE,
            fixture(include_str!("fixtures/spec_030/resume-cast-bar.hex")),
            ServerWorldPayload::SmsgResumeCastBar(
                SmsgResumeCastBar::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/resume-cast-bar.hex"
                )))
                .expect("SPEC-030 resume-cast-bar fixture is valid"),
            ),
        ),
        (
            SmsgSpellDelayed::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-delayed.hex")),
            ServerWorldPayload::SmsgSpellDelayed(
                SmsgSpellDelayed::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-delayed.hex"
                )))
                .expect("SPEC-030 spell-delayed fixture is valid"),
            ),
        ),
        (
            SmsgSpellFailedOther::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-failed-other.hex")),
            ServerWorldPayload::SmsgSpellFailedOther(
                SmsgSpellFailedOther::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-failed-other.hex"
                )))
                .expect("SPEC-030 spell-failed-other fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = empty_server_context();

    for (raw_opcode, body, expected) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted S→C spell message resolves and decodes");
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
fn server_fixed_spell_opcodes_use_spec_030_owner_codecs() {
    let cases = [
        (
            SmsgNotifyDestLocSpellCast::OPCODE,
            fixture(include_str!(
                "fixtures/spec_030/notify-dest-loc-spell-cast.hex"
            )),
            ServerWorldPayload::SmsgNotifyDestLocSpellCast(
                SmsgNotifyDestLocSpellCast::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/notify-dest-loc-spell-cast.hex"
                )))
                .expect("SPEC-030 destination-notification fixture is valid"),
            ),
        ),
        (
            SmsgSetProjectilePosition::OPCODE,
            fixture(include_str!(
                "fixtures/spec_030/projectile-position-server.hex"
            )),
            ServerWorldPayload::SmsgSetProjectilePosition(
                SmsgSetProjectilePosition::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/projectile-position-server.hex"
                )))
                .expect("SPEC-030 server projectile-position fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = empty_server_context();

    for (raw_opcode, body, expected) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted fixed S→C spell message resolves and decodes");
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
fn server_structured_spell_opcodes_use_spec_030_owner_codecs() {
    let cases = [
        (
            SmsgSpellStart::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-start-all-fields.hex")),
            ServerWorldPayload::SmsgSpellStart(
                SmsgSpellStart::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-start-all-fields.hex"
                )))
                .expect("SPEC-030 spell-start fixture is valid"),
            ),
        ),
        (
            SmsgSpellGo::OPCODE,
            fixture(include_str!("fixtures/spec_030/spell-go-all-fields.hex")),
            ServerWorldPayload::SmsgSpellGo(
                SmsgSpellGo::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-go-all-fields.hex"
                )))
                .expect("SPEC-030 spell-go fixture is valid"),
            ),
        ),
        (
            SmsgSpellUpdateChainTargets::OPCODE,
            fixture(include_str!("fixtures/spec_030/chain-targets.hex")),
            ServerWorldPayload::SmsgSpellUpdateChainTargets(
                SmsgSpellUpdateChainTargets::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/chain-targets.hex"
                )))
                .expect("SPEC-030 chain-targets fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = empty_server_context();

    for (raw_opcode, body, expected) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted structured S→C spell message resolves and decodes");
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
fn compound_structured_spell_messages_leave_following_logout_sibling() {
    let context = empty_server_context();
    let limits = WorldDecodeLimits::new(1024);
    let cases = [
        (
            fixture(include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spell-start-with-logout-complete.hex"
            )),
            ServerWorldPayload::SmsgSpellStart(
                SmsgSpellStart::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-start-all-fields.hex"
                )))
                .expect("SPEC-030 spell-start fixture is valid"),
            ),
        ),
        (
            fixture(include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spell-go-with-logout-complete.hex"
            )),
            ServerWorldPayload::SmsgSpellGo(
                SmsgSpellGo::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/spell-go-all-fields.hex"
                )))
                .expect("SPEC-030 spell-go fixture is valid"),
            ),
        ),
        (
            fixture(include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spell-chain-targets-with-logout-complete.hex"
            )),
            ServerWorldPayload::SmsgSpellUpdateChainTargets(
                SmsgSpellUpdateChainTargets::decode_body(&fixture(include_str!(
                    "fixtures/spec_030/chain-targets.hex"
                )))
                .expect("SPEC-030 chain-targets fixture is valid"),
            ),
        ),
    ];

    for (body, spell_payload) in cases {
        let decoded = SmsgMultiplePackets::decode_body_with_context(&body, &limits, &context)
            .expect("spell body ends exactly before following sibling opcode");
        assert_eq!(
            decoded.sequence(0),
            Some(
                [
                    spell_payload,
                    ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
                ]
                .as_slice()
            )
        );
        assert_eq!(
            decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
            body
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_spec_030_dispatch_bodies_stay_typed_and_encodable(
        body in collection::vec(proptest::arbitrary::any::<u8>(), 0..300)
    ) {
        let limits = WorldDecodeLimits::new(1024);
        for raw_opcode in [
            CmsgCastSpell::OPCODE,
            CmsgCancelCast::OPCODE,
            CmsgCancelChanneling::OPCODE,
            CmsgPetCastSpell::OPCODE,
            CmsgSpellClick::OPCODE,
            CmsgUpdateMissileTrajectory::OPCODE,
            CmsgUpdateProjectilePosition::OPCODE,
        ] {
            let opcode = ClientOpcode::new(raw_opcode);
            if let Ok(message) = decode_client_body(opcode, &body, &limits) {
                prop_assert_eq!(message.opcode(), opcode);
                prop_assert!(message.clone().encode_body(ZlibCompressionLevel::None).is_ok());
            }
        }

        let context = empty_server_context();
        for raw_opcode in [
            SmsgSpellStart::OPCODE,
            SmsgSpellGo::OPCODE,
            SmsgSpellFailure::OPCODE,
            SmsgChannelStart::OPCODE,
            SmsgChannelUpdate::OPCODE,
            SmsgResumeCastBar::OPCODE,
            SmsgSpellDelayed::OPCODE,
            SmsgSpellFailedOther::OPCODE,
            SmsgSpellUpdateChainTargets::OPCODE,
            SmsgNotifyDestLocSpellCast::OPCODE,
            SmsgSetProjectilePosition::OPCODE,
        ] {
            let opcode = ServerOpcode::new(raw_opcode);
            if let Ok(message) = decode_server_body(opcode, &body, &limits, &context) {
                prop_assert_eq!(message.opcode(), opcode);
                prop_assert!(message.clone().encode_body(ZlibCompressionLevel::None).is_ok());
            }
        }
    }
}
