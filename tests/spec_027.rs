//! Public byte fixtures and malformed-input tests for SPEC-027 gameobject bodies.

use proptest::prelude::any;
use proptest::prop_assert;
use proptest::prop_assert_eq;
use proptest::proptest;
use wrath_protocol::types::{Guid, PrimitiveError, WireSizedNul};
use wrath_protocol::world::messages::gameobject::{
    AreaTriggerId, CmsgAreaTrigger, CmsgGameObjectReportUse, CmsgGameObjectUse,
    GameObjectAnimationId, GameObjectError, ObjectSoundId, SmsgAreaTriggerMessage,
    SmsgDestructibleBuildingDamage, SmsgGameObjectCustomAnimation, SmsgGameObjectDespawnAnimation,
    SmsgGameObjectPageText, SmsgGameObjectResetState, SmsgPlayObjectSound, SpellId,
};
use wrath_protocol::world::opcode::{CodecStatus, DirectionClaim, EvidenceStatus, opcode_info};

#[expect(
    clippy::expect_used,
    reason = "checked-in hex fixtures contain valid bytes"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16).expect("fixture byte is valid hex"))
        .collect()
}

fn decode_use(input: &[u8]) -> Result<(), GameObjectError> {
    let message = CmsgGameObjectUse::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(CmsgGameObjectUse::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_report_use(input: &[u8]) -> Result<(), GameObjectError> {
    let message = CmsgGameObjectReportUse::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(CmsgGameObjectReportUse::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_custom_animation(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgGameObjectCustomAnimation::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(
        SmsgGameObjectCustomAnimation::decode_body(&encoded)?,
        message
    );
    Ok(())
}

fn decode_area_trigger(input: &[u8]) -> Result<(), GameObjectError> {
    let message = CmsgAreaTrigger::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(CmsgAreaTrigger::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_page_text(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgGameObjectPageText::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(SmsgGameObjectPageText::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_despawn(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgGameObjectDespawnAnimation::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(
        SmsgGameObjectDespawnAnimation::decode_body(&encoded)?,
        message
    );
    Ok(())
}

fn decode_sound(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgPlayObjectSound::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(SmsgPlayObjectSound::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_reset_state(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgGameObjectResetState::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(SmsgGameObjectResetState::decode_body(&encoded)?, message);
    Ok(())
}

fn decode_damage(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgDestructibleBuildingDamage::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(
        SmsgDestructibleBuildingDamage::decode_body(&encoded)?,
        message
    );
    Ok(())
}

fn decode_area_message(input: &[u8]) -> Result<(), GameObjectError> {
    let message = SmsgAreaTriggerMessage::decode_body(input)?;
    let encoded = message.encode_body()?;
    assert_eq!(message.encoded_body_len()?, encoded.len());
    assert_eq!(SmsgAreaTriggerMessage::decode_body(&encoded)?, message);
    Ok(())
}

type DecodeCase = (
    &'static str,
    Vec<u8>,
    fn(&[u8]) -> Result<(), GameObjectError>,
);

#[test]
fn opcode_catalog_matches_reviewed_gameobject_directions_and_disposition() {
    let admitted = [
        (
            0x0032,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x00B1,
            DirectionClaim::Catalogued,
            DirectionClaim::NotIndicated,
        ),
        (
            0x00B3,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x00B4,
            DirectionClaim::Catalogued,
            DirectionClaim::NotIndicated,
        ),
        (
            0x01DF,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x0215,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x0278,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x02A7,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x02B8,
            DirectionClaim::NotIndicated,
            DirectionClaim::Catalogued,
        ),
        (
            0x0481,
            DirectionClaim::Catalogued,
            DirectionClaim::NotIndicated,
        ),
    ];
    for (opcode, client_to_server, server_to_client) in admitted {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(info.direction().client_to_server(), client_to_server);
        assert_eq!(info.direction().server_to_client(), server_to_client);
    }

    let catalog_only = opcode_info(0x0014).unwrap();
    assert_eq!(
        catalog_only.evidence_status(),
        EvidenceStatus::ReviewedCatalogOnly
    );
    assert_eq!(catalog_only.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        catalog_only.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        catalog_only.direction().server_to_client(),
        DirectionClaim::NotIndicated
    );
}

#[test]
fn gameobject_id_newtypes_keep_distinct_namespaces_and_all_u32_bits() {
    let animation_id = GameObjectAnimationId::new(u32::MAX);
    let trigger_id = AreaTriggerId::new(u32::MAX);
    let sound_id = ObjectSoundId::new(u32::MAX);
    let spell_id = SpellId::new(u32::MAX);

    assert_eq!(animation_id.value(), u32::MAX);
    assert_eq!(trigger_id.value(), u32::MAX);
    assert_eq!(sound_id.value(), u32::MAX);
    assert_eq!(spell_id.value(), u32::MAX);
}

#[test]
fn client_gameobject_use_and_report_use_match_independent_full_guid_bytes() {
    let use_bytes = fixture(include_str!("fixtures/spec_027/gameobject-use.hex"));
    let use_message = CmsgGameObjectUse::decode_body(&use_bytes).unwrap();
    assert_eq!(CmsgGameObjectUse::OPCODE, 0x00B1);
    assert_eq!(use_message.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(use_message.encoded_body_len().unwrap(), 8);
    assert_eq!(use_message.encode_body().unwrap(), use_bytes);
    assert_eq!(
        CmsgGameObjectUse::try_new(Guid::new(0xFEDC_BA98_7654_3210))
            .unwrap()
            .encode_body()
            .unwrap(),
        use_bytes
    );

    let report_bytes = fixture(include_str!("fixtures/spec_027/report-use.hex"));
    let report_message = CmsgGameObjectReportUse::decode_body(&report_bytes).unwrap();
    assert_eq!(CmsgGameObjectReportUse::OPCODE, 0x0481);
    assert_eq!(report_message.guid(), Guid::new(0x8877_6655_4433_2211));
    assert_eq!(report_message.encoded_body_len().unwrap(), 8);
    assert_eq!(report_message.encode_body().unwrap(), report_bytes);
    assert_eq!(
        CmsgGameObjectReportUse::try_new(Guid::new(0x8877_6655_4433_2211))
            .unwrap()
            .encode_body()
            .unwrap(),
        report_bytes
    );
}

#[test]
fn gameobject_use_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!(
        "fixtures/spec_027/gameobject-use-guid-zero.hex"
    ));
    let zero_message = CmsgGameObjectUse::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        CmsgGameObjectUse::try_new(zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_027/gameobject-use-guid-max.hex"
    ));
    let maximum_message = CmsgGameObjectUse::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        CmsgGameObjectUse::try_new(maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn report_use_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!("fixtures/spec_027/report-use-guid-zero.hex"));
    let zero_message = CmsgGameObjectReportUse::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        CmsgGameObjectReportUse::try_new(zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!("fixtures/spec_027/report-use-guid-max.hex"));
    let maximum_message = CmsgGameObjectReportUse::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        CmsgGameObjectReportUse::try_new(maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn custom_animation_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!(
        "fixtures/spec_027/custom-animation-guid-zero.hex"
    ));
    let zero_message = SmsgGameObjectCustomAnimation::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(
        zero_message.animation_id(),
        GameObjectAnimationId::new(0x1122_3344)
    );
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        SmsgGameObjectCustomAnimation::try_new(zero, GameObjectAnimationId::new(0x1122_3344))
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_027/custom-animation-guid-max.hex"
    ));
    let maximum_message = SmsgGameObjectCustomAnimation::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.animation_id(),
        GameObjectAnimationId::new(0x1122_3344)
    );
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        SmsgGameObjectCustomAnimation::try_new(maximum, GameObjectAnimationId::new(0x1122_3344))
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn page_text_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!("fixtures/spec_027/page-text-guid-zero.hex"));
    let zero_message = SmsgGameObjectPageText::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        SmsgGameObjectPageText::try_new(zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!("fixtures/spec_027/page-text-guid-max.hex"));
    let maximum_message = SmsgGameObjectPageText::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        SmsgGameObjectPageText::try_new(maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn despawn_animation_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!(
        "fixtures/spec_027/despawn-animation-guid-zero.hex"
    ));
    let zero_message = SmsgGameObjectDespawnAnimation::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        SmsgGameObjectDespawnAnimation::try_new(zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_027/despawn-animation-guid-max.hex"
    ));
    let maximum_message = SmsgGameObjectDespawnAnimation::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        SmsgGameObjectDespawnAnimation::try_new(maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn object_sound_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!(
        "fixtures/spec_027/play-object-sound-guid-zero.hex"
    ));
    let zero_message = SmsgPlayObjectSound::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.sound_id(), ObjectSoundId::new(0x89AB_CDEF));
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        SmsgPlayObjectSound::try_new(ObjectSoundId::new(0x89AB_CDEF), zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_027/play-object-sound-guid-max.hex"
    ));
    let maximum_message = SmsgPlayObjectSound::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(maximum_message.sound_id(), ObjectSoundId::new(0x89AB_CDEF));
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        SmsgPlayObjectSound::try_new(ObjectSoundId::new(0x89AB_CDEF), maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn reset_state_guid_zero_and_maximum_fixtures_are_exact() {
    let zero = Guid::new(0);
    let maximum = Guid::new(u64::MAX);
    let zero_bytes = fixture(include_str!("fixtures/spec_027/reset-state-guid-zero.hex"));
    let zero_message = SmsgGameObjectResetState::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_message.guid(), zero);
    assert_eq!(zero_message.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(
        SmsgGameObjectResetState::try_new(zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_bytes
    );

    let maximum_bytes = fixture(include_str!("fixtures/spec_027/reset-state-guid-max.hex"));
    let maximum_message = SmsgGameObjectResetState::decode_body(&maximum_bytes).unwrap();
    assert_eq!(maximum_message.guid(), maximum);
    assert_eq!(
        maximum_message.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(
        SmsgGameObjectResetState::try_new(maximum)
            .unwrap()
            .encode_body()
            .unwrap(),
        maximum_bytes
    );
}

#[test]
fn custom_animation_and_area_trigger_preserve_raw_u32_values() {
    let animation_bytes = fixture(include_str!(
        "fixtures/spec_027/custom-animation-raw-id.hex"
    ));
    let animation = SmsgGameObjectCustomAnimation::decode_body(&animation_bytes).unwrap();
    assert_eq!(SmsgGameObjectCustomAnimation::OPCODE, 0x00B3);
    assert_eq!(animation.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(
        animation.animation_id(),
        GameObjectAnimationId::new(u32::MAX)
    );
    assert_eq!(animation.encoded_body_len().unwrap(), 12);
    assert_eq!(animation.encode_body().unwrap(), animation_bytes);
    assert_eq!(
        SmsgGameObjectCustomAnimation::try_new(
            Guid::new(0xFEDC_BA98_7654_3210),
            GameObjectAnimationId::new(u32::MAX),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        animation_bytes
    );

    let zero_animation_bytes = fixture(include_str!(
        "fixtures/spec_027/custom-animation-zero-id.hex"
    ));
    let zero_animation = SmsgGameObjectCustomAnimation::decode_body(&zero_animation_bytes).unwrap();
    assert_eq!(zero_animation.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(zero_animation.animation_id(), GameObjectAnimationId::new(0));
    assert_eq!(zero_animation.encoded_body_len().unwrap(), 12);
    assert_eq!(zero_animation.encode_body().unwrap(), zero_animation_bytes);
    assert_eq!(
        SmsgGameObjectCustomAnimation::try_new(
            Guid::new(0xFEDC_BA98_7654_3210),
            GameObjectAnimationId::new(0),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        zero_animation_bytes
    );

    let trigger_bytes = fixture(include_str!("fixtures/spec_027/area-trigger-raw-id.hex"));
    let trigger = CmsgAreaTrigger::decode_body(&trigger_bytes).unwrap();
    assert_eq!(CmsgAreaTrigger::OPCODE, 0x00B4);
    assert_eq!(trigger.trigger_id(), AreaTriggerId::new(0x89AB_CDEF));
    assert_eq!(trigger.encoded_body_len().unwrap(), 4);
    assert_eq!(trigger.encode_body().unwrap(), trigger_bytes);
    assert_eq!(
        CmsgAreaTrigger::try_new(AreaTriggerId::new(0x89AB_CDEF))
            .unwrap()
            .encode_body()
            .unwrap(),
        trigger_bytes
    );
    let max_trigger_bytes = fixture(include_str!("fixtures/spec_027/area-trigger-max-id.hex"));
    let max_trigger = CmsgAreaTrigger::decode_body(&max_trigger_bytes).unwrap();
    assert_eq!(max_trigger.trigger_id(), AreaTriggerId::new(u32::MAX));
    assert_eq!(max_trigger.encoded_body_len().unwrap(), 4);
    assert_eq!(max_trigger.encode_body().unwrap(), max_trigger_bytes);
    assert_eq!(
        CmsgAreaTrigger::try_new(AreaTriggerId::new(u32::MAX))
            .unwrap()
            .encode_body()
            .unwrap(),
        max_trigger_bytes
    );

    let zero_trigger_bytes = fixture(include_str!("fixtures/spec_027/area-trigger-zero-id.hex"));
    let zero_trigger = CmsgAreaTrigger::decode_body(&zero_trigger_bytes).unwrap();
    assert_eq!(zero_trigger.trigger_id(), AreaTriggerId::new(0));
    assert_eq!(zero_trigger.encoded_body_len().unwrap(), 4);
    assert_eq!(zero_trigger.encode_body().unwrap(), zero_trigger_bytes);
    assert_eq!(
        CmsgAreaTrigger::try_new(AreaTriggerId::new(0))
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_trigger_bytes
    );
}

#[test]
fn page_despawn_sound_and_reset_bodies_have_independent_exact_layouts() {
    let page_bytes = fixture(include_str!("fixtures/spec_027/page-text.hex"));
    let page = SmsgGameObjectPageText::decode_body(&page_bytes).unwrap();
    assert_eq!(SmsgGameObjectPageText::OPCODE, 0x01DF);
    assert_eq!(page.guid(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(page.encoded_body_len().unwrap(), 8);
    assert_eq!(page.encode_body().unwrap(), page_bytes);
    assert_eq!(
        SmsgGameObjectPageText::try_new(Guid::new(0x0102_0304_0506_0708))
            .unwrap()
            .encode_body()
            .unwrap(),
        page_bytes
    );

    let despawn_bytes = fixture(include_str!("fixtures/spec_027/despawn-animation.hex"));
    let despawn = SmsgGameObjectDespawnAnimation::decode_body(&despawn_bytes).unwrap();
    assert_eq!(SmsgGameObjectDespawnAnimation::OPCODE, 0x0215);
    assert_eq!(despawn.guid(), Guid::new(0x8877_6655_4433_2211));
    assert_eq!(despawn.encoded_body_len().unwrap(), 8);
    assert_eq!(despawn.encode_body().unwrap(), despawn_bytes);
    assert_eq!(
        SmsgGameObjectDespawnAnimation::try_new(Guid::new(0x8877_6655_4433_2211))
            .unwrap()
            .encode_body()
            .unwrap(),
        despawn_bytes
    );

    let sound_bytes = fixture(include_str!("fixtures/spec_027/play-object-sound.hex"));
    let sound = SmsgPlayObjectSound::decode_body(&sound_bytes).unwrap();
    assert_eq!(SmsgPlayObjectSound::OPCODE, 0x0278);
    assert_eq!(sound.sound_id(), ObjectSoundId::new(0x89AB_CDEF));
    assert_eq!(sound.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(sound.encoded_body_len().unwrap(), 12);
    assert_eq!(sound.encode_body().unwrap(), sound_bytes);
    assert_eq!(
        SmsgPlayObjectSound::try_new(
            ObjectSoundId::new(0x89AB_CDEF),
            Guid::new(0xFEDC_BA98_7654_3210),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        sound_bytes
    );
    let max_sound_bytes = fixture(include_str!(
        "fixtures/spec_027/play-object-sound-max-id.hex"
    ));
    let max_sound = SmsgPlayObjectSound::decode_body(&max_sound_bytes).unwrap();
    assert_eq!(max_sound.sound_id(), ObjectSoundId::new(u32::MAX));
    assert_eq!(max_sound.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(max_sound.encoded_body_len().unwrap(), 12);
    assert_eq!(max_sound.encode_body().unwrap(), max_sound_bytes);
    assert_eq!(
        SmsgPlayObjectSound::try_new(
            ObjectSoundId::new(u32::MAX),
            Guid::new(0xFEDC_BA98_7654_3210),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        max_sound_bytes
    );

    let zero_sound_bytes = fixture(include_str!(
        "fixtures/spec_027/play-object-sound-zero-id.hex"
    ));
    let zero_sound = SmsgPlayObjectSound::decode_body(&zero_sound_bytes).unwrap();
    assert_eq!(zero_sound.sound_id(), ObjectSoundId::new(0));
    assert_eq!(zero_sound.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(zero_sound.encoded_body_len().unwrap(), 12);
    assert_eq!(zero_sound.encode_body().unwrap(), zero_sound_bytes);
    assert_eq!(
        SmsgPlayObjectSound::try_new(ObjectSoundId::new(0), Guid::new(0xFEDC_BA98_7654_3210),)
            .unwrap()
            .encode_body()
            .unwrap(),
        zero_sound_bytes
    );

    let reset_bytes = fixture(include_str!("fixtures/spec_027/reset-state.hex"));
    let reset = SmsgGameObjectResetState::decode_body(&reset_bytes).unwrap();
    assert_eq!(SmsgGameObjectResetState::OPCODE, 0x02A7);
    assert_eq!(reset.guid(), Guid::new(0xFEDC_BA98_7654_3210));
    assert_eq!(reset.encoded_body_len().unwrap(), 8);
    assert_eq!(reset.encode_body().unwrap(), reset_bytes);
    assert_eq!(
        SmsgGameObjectResetState::try_new(Guid::new(0xFEDC_BA98_7654_3210))
            .unwrap()
            .encode_body()
            .unwrap(),
        reset_bytes
    );
}

#[test]
fn destructible_damage_reads_mixed_packed_guids_and_signed_change() {
    let bytes = fixture(include_str!(
        "fixtures/spec_027/destructible-damage-mixed-packed.hex"
    ));
    let message = SmsgDestructibleBuildingDamage::decode_body(&bytes).unwrap();
    assert_eq!(SmsgDestructibleBuildingDamage::OPCODE, 0x0032);
    assert_eq!(message.building(), Guid::new(0x0807_0605_0403_0201));
    assert_eq!(message.attacker(), Guid::new(0));
    assert_eq!(message.player(), Guid::new(0x0000_0004_0000_0002));
    assert_eq!(message.change(), -1_985_229_329);
    assert_eq!(message.spell_id(), SpellId::new(0xFEDC_BA98));
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert_eq!(
        SmsgDestructibleBuildingDamage::try_new(
            Guid::new(0x0807_0605_0403_0201),
            Guid::new(0),
            Guid::new(0x0000_0004_0000_0002),
            -1_985_229_329,
            SpellId::new(0xFEDC_BA98),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        bytes
    );
}

#[test]
fn destructible_damage_covers_minimum_maximum_and_noncanonical_packed_inputs() {
    let minimum = fixture(include_str!(
        "fixtures/spec_027/destructible-damage-min.hex"
    ));
    let minimum_message = SmsgDestructibleBuildingDamage::decode_body(&minimum).unwrap();
    assert_eq!(minimum.len(), 11);
    assert_eq!(minimum_message.building(), Guid::new(0));
    assert_eq!(minimum_message.attacker(), Guid::new(0));
    assert_eq!(minimum_message.player(), Guid::new(0));
    assert_eq!(minimum_message.change(), 0);
    assert_eq!(minimum_message.encode_body().unwrap(), minimum);
    assert_eq!(
        SmsgDestructibleBuildingDamage::try_new(
            Guid::new(0),
            Guid::new(0),
            Guid::new(0),
            0,
            SpellId::new(0),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        minimum
    );

    let positive = fixture(include_str!(
        "fixtures/spec_027/destructible-damage-positive-change.hex"
    ));
    let positive_message = SmsgDestructibleBuildingDamage::decode_body(&positive).unwrap();
    assert_eq!(positive_message.change(), i32::MAX);
    assert_eq!(positive_message.spell_id(), SpellId::new(0xA1B2_C3D4));
    assert_eq!(positive_message.encoded_body_len().unwrap(), positive.len());
    assert_eq!(positive_message.encode_body().unwrap(), positive);
    assert_eq!(
        SmsgDestructibleBuildingDamage::try_new(
            Guid::new(0),
            Guid::new(0),
            Guid::new(0),
            i32::MAX,
            SpellId::new(0xA1B2_C3D4),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        positive
    );

    let maximum = fixture(include_str!(
        "fixtures/spec_027/destructible-damage-max-packed.hex"
    ));
    let maximum_message = SmsgDestructibleBuildingDamage::decode_body(&maximum).unwrap();
    assert_eq!(maximum.len(), 35);
    assert_eq!(maximum_message.building(), Guid::new(0x0807_0605_0403_0201));
    assert_eq!(maximum_message.attacker(), Guid::new(0x0807_0605_0403_0201));
    assert_eq!(maximum_message.player(), Guid::new(0x0807_0605_0403_0201));
    assert_eq!(maximum_message.change(), i32::MIN);
    assert_eq!(maximum_message.spell_id(), SpellId::new(u32::MAX));
    assert_eq!(maximum_message.encode_body().unwrap(), maximum);
    let all_guid = Guid::new(0x0807_0605_0403_0201);
    assert_eq!(
        SmsgDestructibleBuildingDamage::try_new(
            all_guid,
            all_guid,
            all_guid,
            i32::MIN,
            SpellId::new(u32::MAX),
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        maximum
    );

    let noncanonical = fixture(include_str!(
        "fixtures/spec_027/destructible-damage-noncanonical-selected-zero.hex"
    ));
    let noncanonical_message = SmsgDestructibleBuildingDamage::decode_body(&noncanonical).unwrap();
    assert_eq!(noncanonical.len(), 12);
    assert_eq!(noncanonical_message.building(), Guid::new(0));
    assert_eq!(noncanonical_message.attacker(), Guid::new(0));
    assert_eq!(noncanonical_message.player(), Guid::new(0));
    assert_eq!(
        noncanonical_message.encoded_body_len().unwrap(),
        minimum.len()
    );
    assert_eq!(noncanonical_message.change(), 0);
    assert_eq!(noncanonical_message.spell_id(), SpellId::new(0));
    assert_eq!(noncanonical_message.encode_body().unwrap(), minimum);
}

#[test]
fn area_trigger_message_preserves_counted_raw_bytes_and_exact_length() {
    let bytes = fixture(include_str!("fixtures/spec_027/area-trigger-message.hex"));
    let message = SmsgAreaTriggerMessage::decode_body(&bytes).unwrap();
    assert_eq!(SmsgAreaTriggerMessage::OPCODE, 0x02B8);
    assert_eq!(message.message().as_bytes(), b"Hello");
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert_eq!(
        SmsgAreaTriggerMessage::try_new(WireSizedNul::try_from(b"Hello".to_vec()).unwrap())
            .unwrap()
            .encode_body()
            .unwrap(),
        bytes
    );

    let raw_bytes = fixture(include_str!(
        "fixtures/spec_027/area-trigger-message-raw-bytes.hex"
    ));
    let raw_message = SmsgAreaTriggerMessage::decode_body(&raw_bytes).unwrap();
    assert_eq!(raw_message.message().as_bytes(), &[0xFF, 0, 0x80]);
    assert_eq!(raw_message.encode_body().unwrap(), raw_bytes);
    assert_eq!(
        SmsgAreaTriggerMessage::try_new(WireSizedNul::try_from(vec![0xFF, 0, 0x80]).unwrap())
            .unwrap()
            .encode_body()
            .unwrap(),
        raw_bytes
    );

    let empty_bytes = fixture(include_str!(
        "fixtures/spec_027/area-trigger-message-empty.hex"
    ));
    let empty =
        SmsgAreaTriggerMessage::try_new(WireSizedNul::try_from(Vec::new()).unwrap()).unwrap();
    assert_eq!(empty.encoded_body_len().unwrap(), empty_bytes.len());
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    let decoded_empty = SmsgAreaTriggerMessage::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty.message().as_bytes(), b"");
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), empty_bytes.len());
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);
}

#[test]
fn area_trigger_message_rejects_azerothcore_multiline_c_string_suffix() {
    let bytes = fixture(include_str!(
        "fixtures/spec_027/area-trigger-message-ac-multiline-mismatch.hex"
    ));
    assert!(matches!(
        SmsgAreaTriggerMessage::decode_body(&bytes),
        Err(GameObjectError::Primitive(
            PrimitiveError::InvalidTerminator {
                offset: 5,
                actual: b'\n'
            }
        ))
    ));
}

#[test]
fn area_trigger_message_has_no_reference_generated_8000_byte_cap() {
    let content = vec![b'A'; 8_000];
    let message =
        SmsgAreaTriggerMessage::try_new(WireSizedNul::try_from(content.clone()).unwrap()).unwrap();
    let bytes = message.encode_body().unwrap();
    assert_eq!(bytes.len(), 8_005);
    assert_eq!(&bytes[..4], &[0x41, 0x1F, 0, 0]);
    let decoded = SmsgAreaTriggerMessage::decode_body(&bytes).unwrap();
    assert_eq!(decoded.message().as_bytes(), content);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
}

#[test]
fn malformed_sized_nul_lengths_and_terminators_are_typed_errors() {
    assert!(matches!(
        SmsgAreaTriggerMessage::decode_body(&[0, 0, 0, 0]),
        Err(GameObjectError::Primitive(
            PrimitiveError::InvalidSizedNulLength { actual: 0 }
        ))
    ));
    assert!(matches!(
        SmsgAreaTriggerMessage::decode_body(&[1, 0, 0, 0, b'A']),
        Err(GameObjectError::Primitive(
            PrimitiveError::InvalidTerminator { actual: b'A', .. }
        ))
    ));
    assert!(SmsgAreaTriggerMessage::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]).is_err());
    assert!(SmsgAreaTriggerMessage::decode_body(&[5, 0, 0, 0, b'A']).is_err());
    assert!(SmsgAreaTriggerMessage::decode_body(&[1, 0, 0, 0, 0, 0]).is_err());
}

fn reviewed_decode_cases_first() -> [DecodeCase; 12] {
    [
        (
            "gameobject use",
            fixture(include_str!("fixtures/spec_027/gameobject-use.hex")),
            decode_use,
        ),
        (
            "report use",
            fixture(include_str!("fixtures/spec_027/report-use.hex")),
            decode_report_use,
        ),
        (
            "custom animation",
            fixture(include_str!(
                "fixtures/spec_027/custom-animation-raw-id.hex"
            )),
            decode_custom_animation,
        ),
        (
            "custom animation zero ID",
            fixture(include_str!(
                "fixtures/spec_027/custom-animation-zero-id.hex"
            )),
            decode_custom_animation,
        ),
        (
            "area trigger",
            fixture(include_str!("fixtures/spec_027/area-trigger-raw-id.hex")),
            decode_area_trigger,
        ),
        (
            "area trigger zero ID",
            fixture(include_str!("fixtures/spec_027/area-trigger-zero-id.hex")),
            decode_area_trigger,
        ),
        (
            "area trigger maximum ID",
            fixture(include_str!("fixtures/spec_027/area-trigger-max-id.hex")),
            decode_area_trigger,
        ),
        (
            "page text",
            fixture(include_str!("fixtures/spec_027/page-text.hex")),
            decode_page_text,
        ),
        (
            "despawn animation",
            fixture(include_str!("fixtures/spec_027/despawn-animation.hex")),
            decode_despawn,
        ),
        (
            "object sound",
            fixture(include_str!("fixtures/spec_027/play-object-sound.hex")),
            decode_sound,
        ),
        (
            "object sound zero ID",
            fixture(include_str!(
                "fixtures/spec_027/play-object-sound-zero-id.hex"
            )),
            decode_sound,
        ),
        (
            "object sound maximum ID",
            fixture(include_str!(
                "fixtures/spec_027/play-object-sound-max-id.hex"
            )),
            decode_sound,
        ),
    ]
}

fn reviewed_decode_cases_second() -> [DecodeCase; 9] {
    [
        (
            "reset state",
            fixture(include_str!("fixtures/spec_027/reset-state.hex")),
            decode_reset_state,
        ),
        (
            "damage mixed",
            fixture(include_str!(
                "fixtures/spec_027/destructible-damage-mixed-packed.hex"
            )),
            decode_damage,
        ),
        (
            "damage minimum",
            fixture(include_str!(
                "fixtures/spec_027/destructible-damage-min.hex"
            )),
            decode_damage,
        ),
        (
            "damage maximum",
            fixture(include_str!(
                "fixtures/spec_027/destructible-damage-max-packed.hex"
            )),
            decode_damage,
        ),
        (
            "damage positive change",
            fixture(include_str!(
                "fixtures/spec_027/destructible-damage-positive-change.hex"
            )),
            decode_damage,
        ),
        (
            "damage noncanonical",
            fixture(include_str!(
                "fixtures/spec_027/destructible-damage-noncanonical-selected-zero.hex"
            )),
            decode_damage,
        ),
        (
            "area message",
            fixture(include_str!("fixtures/spec_027/area-trigger-message.hex")),
            decode_area_message,
        ),
        (
            "area message empty",
            fixture(include_str!(
                "fixtures/spec_027/area-trigger-message-empty.hex"
            )),
            decode_area_message,
        ),
        (
            "area message raw bytes",
            fixture(include_str!(
                "fixtures/spec_027/area-trigger-message-raw-bytes.hex"
            )),
            decode_area_message,
        ),
    ]
}

fn reviewed_decode_cases_third() -> [DecodeCase; 14] {
    [
        (
            "gameobject use zero full GUID",
            fixture(include_str!(
                "fixtures/spec_027/gameobject-use-guid-zero.hex"
            )),
            decode_use,
        ),
        (
            "gameobject use maximum full GUID",
            fixture(include_str!(
                "fixtures/spec_027/gameobject-use-guid-max.hex"
            )),
            decode_use,
        ),
        (
            "report use zero full GUID",
            fixture(include_str!("fixtures/spec_027/report-use-guid-zero.hex")),
            decode_report_use,
        ),
        (
            "report use maximum full GUID",
            fixture(include_str!("fixtures/spec_027/report-use-guid-max.hex")),
            decode_report_use,
        ),
        (
            "custom animation zero full GUID",
            fixture(include_str!(
                "fixtures/spec_027/custom-animation-guid-zero.hex"
            )),
            decode_custom_animation,
        ),
        (
            "custom animation maximum full GUID",
            fixture(include_str!(
                "fixtures/spec_027/custom-animation-guid-max.hex"
            )),
            decode_custom_animation,
        ),
        (
            "page text zero full GUID",
            fixture(include_str!("fixtures/spec_027/page-text-guid-zero.hex")),
            decode_page_text,
        ),
        (
            "page text maximum full GUID",
            fixture(include_str!("fixtures/spec_027/page-text-guid-max.hex")),
            decode_page_text,
        ),
        (
            "despawn animation zero full GUID",
            fixture(include_str!(
                "fixtures/spec_027/despawn-animation-guid-zero.hex"
            )),
            decode_despawn,
        ),
        (
            "despawn animation maximum full GUID",
            fixture(include_str!(
                "fixtures/spec_027/despawn-animation-guid-max.hex"
            )),
            decode_despawn,
        ),
        (
            "object sound zero full GUID",
            fixture(include_str!(
                "fixtures/spec_027/play-object-sound-guid-zero.hex"
            )),
            decode_sound,
        ),
        (
            "object sound maximum full GUID",
            fixture(include_str!(
                "fixtures/spec_027/play-object-sound-guid-max.hex"
            )),
            decode_sound,
        ),
        (
            "reset state zero full GUID",
            fixture(include_str!("fixtures/spec_027/reset-state-guid-zero.hex")),
            decode_reset_state,
        ),
        (
            "reset state maximum full GUID",
            fixture(include_str!("fixtures/spec_027/reset-state-guid-max.hex")),
            decode_reset_state,
        ),
    ]
}

fn assert_decode_cases_reject_prefixes_and_trailing(cases: &[DecodeCase]) {
    for (label, bytes, decode) in cases {
        for end in 0..bytes.len() {
            let rejected = bytes
                .get(..end)
                .is_some_and(|prefix| decode(prefix).is_err());
            assert!(rejected, "{label}: prefix {end}");
        }
        let mut trailing = bytes.clone();
        trailing.push(0xA5);
        assert!(decode(&trailing).is_err(), "{label}: trailing byte");
    }
}

#[test]
fn every_reviewed_body_rejects_all_strict_prefixes_and_trailing_bytes() {
    assert_decode_cases_reject_prefixes_and_trailing(&reviewed_decode_cases_first());
    assert_decode_cases_reject_prefixes_and_trailing(&reviewed_decode_cases_second());
    assert_decode_cases_reject_prefixes_and_trailing(&reviewed_decode_cases_third());
}

proptest! {
    #[test]
    fn arbitrary_body_bytes_never_panic_and_successful_decodes_reencode_validly(
        input in proptest::collection::vec(any::<u8>(), 0..128)
    ) {
        for (label, bytes, decode) in reviewed_decode_cases_first()
            .iter()
            .chain(reviewed_decode_cases_second().iter())
            .chain(reviewed_decode_cases_third().iter())
        {
            prop_assert!(decode(bytes).is_ok(), "valid fixture failed: {label}");
        }

        if let Ok(message) = CmsgGameObjectUse::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgGameObjectUse::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = CmsgGameObjectReportUse::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgGameObjectReportUse::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgGameObjectCustomAnimation::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgGameObjectCustomAnimation::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = CmsgAreaTrigger::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgAreaTrigger::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgGameObjectPageText::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgGameObjectPageText::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgGameObjectDespawnAnimation::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgGameObjectDespawnAnimation::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgPlayObjectSound::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgPlayObjectSound::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgGameObjectResetState::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgGameObjectResetState::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgDestructibleBuildingDamage::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgDestructibleBuildingDamage::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgAreaTriggerMessage::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgAreaTriggerMessage::decode_body(&encoded).unwrap(), message);
        }
    }

    #[test]
    fn packed_damage_round_trips_arbitrary_guid_and_integer_bits(
        building in any::<u64>(),
        attacker in any::<u64>(),
        player in any::<u64>(),
        change in any::<i32>(),
        spell_id in any::<u32>(),
    ) {
        let message = SmsgDestructibleBuildingDamage::try_new(
            Guid::new(building),
            Guid::new(attacker),
            Guid::new(player),
            change,
            SpellId::new(spell_id),
        ).unwrap();
        let bytes = message.encode_body().unwrap();
        let decoded = SmsgDestructibleBuildingDamage::decode_body(&bytes).unwrap();
        prop_assert_eq!(decoded, message);
        prop_assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    }
}
