//! Public exact-byte tests for the build-12340 sparse update-values core.

use proptest::collection;
use proptest::prelude::any;
use proptest::prop_assert;
use proptest::prop_assert_eq;
use proptest::proptest;
use wrath_protocol::types::{F32Bits, Guid};
use wrath_protocol::world::update::fields::{
    FieldIndex, SkillInfoValue, UpdateFieldError, UpdateFields, VisibleItemValue,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16))
        .collect()
}

#[test]
fn sparse_mask_matches_independent_literal() -> TestResult {
    let bytes = fixture("01 81 00 00 00 44 33 22 11 88 77 66 55")?;
    let fields = UpdateFields::decode_values(&bytes)?;
    assert_eq!(fields.present_count(), 2);
    assert_eq!(fields.get(FieldIndex::new(0)?), Some(0x1122_3344));
    assert_eq!(fields.get(FieldIndex::new(7)?), Some(0x5566_7788));
    assert_eq!(fields.encoded_values_len()?, bytes.len());
    assert_eq!(fields.encode_values()?, bytes);

    let health = fixture(include_str!("fixtures/spec_025/health.hex"))?;
    let fields = UpdateFields::decode_values(&health)?;
    assert_eq!(fields.get(FieldIndex::new(24)?), Some(0x1122_3344));
    assert_eq!(fields.get(FieldIndex::new(2)?), None);
    assert_eq!(fields.encode_values()?, health);
    Ok(())
}

#[test]
fn cross_word_mask_and_maximum_index_match_literals() -> TestResult {
    let cross = fixture(
        "03 00 00 00 80 01 00 00 80 01 00 00 00 44 33 22 11 88 77 66 55 cc bb aa 99 00 ff ee dd",
    )?;
    let fields = UpdateFields::decode_values(&cross)?;
    for (index, expected) in [
        (31, 0x1122_3344),
        (32, 0x5566_7788),
        (63, 0x99aa_bbcc),
        (64, 0xddee_ff00),
    ] {
        assert_eq!(fields.get(FieldIndex::new(index)?), Some(expected));
    }
    assert_eq!(fields.encode_values()?, cross);

    let maximum = fixture(include_str!("fixtures/spec_025/max-index.hex"))?;
    let fields = UpdateFields::decode_values(&maximum)?;
    assert_eq!(fields.get(FieldIndex::new(1_343)?), Some(0x89ab_cdef));
    assert_eq!(fields.encode_values()?, maximum);
    assert!(FieldIndex::new(1_344).is_err());
    Ok(())
}

#[test]
fn native_mask_limits_and_maximum_representable_values_match_literals() -> TestResult {
    let over_count = fixture(include_str!("fixtures/spec_025/mask-over-max-count.hex"))?;
    assert!(matches!(
        UpdateFields::decode_values(&over_count),
        Err(UpdateFieldError::InvalidMaskWordCount { count: 43 })
    ));
    assert!(matches!(
        UpdateFields::decode_values_prefix(&[43]),
        Err(UpdateFieldError::InvalidMaskWordCount { count: 43 })
    ));

    let maximum = fixture(include_str!("fixtures/spec_025/max-count.hex"))?;
    assert_eq!(maximum.len(), 5_545);
    let fields = UpdateFields::decode_values(&maximum)?;
    assert_eq!(fields.present_count(), 1_344);
    assert_eq!(fields.get(FieldIndex::new(0)?), Some(0xa000_0000));
    assert_eq!(fields.get(FieldIndex::new(1_343)?), Some(0xa000_053f));
    assert_eq!(fields.encoded_values_len()?, maximum.len());
    assert_eq!(fields.encode_values()?, maximum);
    Ok(())
}

#[test]
fn zero_presence_padding_and_trailing_bytes_are_distinct() -> TestResult {
    let empty = UpdateFields::decode_values(&[0])?;
    assert!(empty.is_empty());
    assert_eq!(empty.encode_values()?, [0]);

    let zero = fixture("01 80 00 00 00 00 00 00 00")?;
    let fields = UpdateFields::decode_values(&zero)?;
    assert_eq!(fields.get(FieldIndex::new(7)?), Some(0));
    assert!(!fields.is_empty());
    assert_eq!(fields.encode_values()?, zero);

    let padded = fixture(include_str!("fixtures/spec_025/padded.hex"))?;
    let padded_fields = UpdateFields::decode_values(&padded)?;
    assert_eq!(
        padded_fields.encode_values()?,
        fixture(include_str!("fixtures/spec_025/sparse.hex"))?
    );

    let mut trailing = zero.clone();
    trailing.push(0xff);
    assert!(UpdateFields::decode_values(&trailing).is_err());
    let (prefix, consumed) = UpdateFields::decode_values_prefix(&trailing)?;
    assert_eq!(consumed, zero.len());
    assert_eq!(prefix, UpdateFields::decode_values(&zero)?);
    Ok(())
}

#[test]
fn guid_access_preserves_low_high_order_and_reports_partial_presence() -> TestResult {
    let full = UpdateFields::decode_values(&fixture("01 03 00 00 00 44 33 22 11 88 77 66 55")?)?;
    assert_eq!(
        full.get_guid(FieldIndex::new(0)?)?,
        Some(Guid::new(0x5566_7788_1122_3344))
    );

    let partial = UpdateFields::decode_values(&fixture("01 01 00 00 00 44 33 22 11")?)?;
    assert!(matches!(
        partial.get_guid(FieldIndex::new(0)?),
        Err(UpdateFieldError::PartialField { .. })
    ));
    assert!(matches!(
        UpdateFields::decode_values(&fixture("01 02 00 00 00 88 77 66 55")?)?
            .get_guid(FieldIndex::new(0)?),
        Err(UpdateFieldError::PartialField {
            start,
            expected_words: 2,
            present_words: 1,
        }) if start == FieldIndex::new(0)?
    ));
    Ok(())
}

#[test]
fn setters_overwrite_keep_zero_and_trim_removed_tail() -> TestResult {
    let zero = FieldIndex::new(0)?;
    let seven = FieldIndex::new(7)?;
    let mut fields = UpdateFields::new();
    assert_eq!(fields.set(zero, 0)?, None);
    assert_eq!(fields.set(zero, 0x1122_3344)?, Some(0));
    assert_eq!(fields.get(zero), Some(0x1122_3344));
    assert_eq!(fields.set(seven, 0)?, None);
    assert_eq!(fields.present_count(), 2);
    assert_eq!(fields.remove(seven), Some(0));
    assert_eq!(
        fields.encode_values()?,
        fixture("01 01 00 00 00 44 33 22 11")?
    );
    assert_eq!(fields.remove(zero), Some(0x1122_3344));
    assert!(fields.is_empty());
    assert_eq!(fields.encode_values()?, [0]);

    let mut guid_fields = UpdateFields::new();
    guid_fields.set_guid(zero, Guid::new(0x5566_7788_1122_3344))?;
    assert_eq!(
        guid_fields.get_guid(zero)?,
        Some(Guid::new(0x5566_7788_1122_3344))
    );
    assert!(
        guid_fields
            .set_guid(FieldIndex::new(1_343)?, Guid::new(1))
            .is_err()
    );
    assert_eq!(
        guid_fields.get_guid(zero)?,
        Some(Guid::new(0x5566_7788_1122_3344))
    );
    Ok(())
}

#[test]
fn every_strict_prefix_of_representative_masks_is_truncated() -> TestResult {
    assert!(UpdateFields::decode_values(&fixture("02 01 00 00 00")?).is_err());
    assert!(UpdateFields::decode_values(&fixture("01 81 00 00 00 44 33 22 11")?).is_err());
    for (id, bytes) in [
        ("sparse", fixture("01 81 00 00 00 44 33 22 11 88 77 66 55")?),
        (
            "cross-word",
            fixture(
                "03 00 00 00 80 01 00 00 80 01 00 00 00 44 33 22 11 88 77 66 55 cc bb aa 99 00 ff ee dd",
            )?,
        ),
    ] {
        for end in 0..bytes.len() {
            let prefix = bytes.get(..end).ok_or("fixture prefix")?;
            assert!(
                UpdateFields::decode_values(prefix).is_err(),
                "{id} prefix {end}"
            );
        }
    }
    Ok(())
}

#[test]
fn named_family_views_share_absolute_sparse_words() -> TestResult {
    let mut fields = UpdateFields::new();
    fields.set(FieldIndex::new(0)?, 0x1122_3344)?;
    fields.set(FieldIndex::new(1)?, 0x5566_7788)?;
    fields.set(FieldIndex::new(4)?, 0x3f80_0000)?;
    fields.set(FieldIndex::new(6)?, 0x0102_0304)?;
    fields.set(FieldIndex::new(7)?, 0x0506_0708)?;
    fields.set(FieldIndex::new(24)?, 0x1020_3040)?;
    fields.set(FieldIndex::new(64)?, 36)?;
    fields.set(FieldIndex::new(136)?, 0xaabb_ccdd)?;
    fields.set(FieldIndex::new(137)?, 0x1122_3344)?;
    fields.set(FieldIndex::new(1325)?, 0xfeed_beef)?;

    let guid = Guid::new(0x5566_7788_1122_3344);
    assert_eq!(fields.object_fields().object_guid()?, Some(guid));
    assert_eq!(
        fields.object_fields().object_scale_x(),
        Some(F32Bits::from_bits(0x3f80_0000))
    );
    assert_eq!(
        fields.item_fields().item_owner()?,
        Some(Guid::new(0x0506_0708_0102_0304))
    );
    assert_eq!(
        fields.item_fields().object_fields().object_guid()?,
        Some(guid)
    );
    assert_eq!(fields.unit_fields().unit_health(), Some(0x1020_3040));
    assert_eq!(fields.container_fields().container_num_slots(), Some(36));
    assert_eq!(
        fields.container_fields().container_slot(35)?,
        Some(Guid::new(0x1122_3344_aabb_ccdd))
    );
    assert_eq!(
        fields.container_fields().item_fields().item_owner()?,
        Some(Guid::new(0x0506_0708_0102_0304))
    );
    assert_eq!(
        fields.player_fields().object_fields().object_guid()?,
        Some(guid)
    );
    assert_eq!(
        fields.player_fields().unit_fields().unit_health(),
        Some(0x1020_3040)
    );
    assert_eq!(
        fields.player_fields().player_pet_spell_power(),
        Some(i32::from_le_bytes(0xfeed_beef_u32.to_le_bytes()))
    );
    assert_eq!(
        fields.game_object_fields().gameobject_created_by()?,
        Some(Guid::new(0x0506_0708_0102_0304))
    );
    assert_eq!(
        fields.dynamic_object_fields().dynamicobject_caster()?,
        Some(Guid::new(0x0506_0708_0102_0304))
    );
    assert_eq!(
        fields.corpse_fields().corpse_owner()?,
        Some(Guid::new(0x0506_0708_0102_0304))
    );
    Ok(())
}

#[test]
fn named_array_endpoints_and_invalid_indices_are_checked() -> TestResult {
    let mut fields = UpdateFields::new();
    let guid = Guid::new(0x8877_6655_4433_2211);
    fields.container_fields_mut().set_container_slot(35, guid)?;
    assert_eq!(fields.container_fields().container_slot(35)?, Some(guid));
    assert!(matches!(
        fields.container_fields_mut().set_container_slot(36, guid),
        Err(UpdateFieldError::InvalidElement {
            index: 36,
            count: 36,
            ..
        })
    ));

    fields.player_fields_mut().set_player_field_inv(149, guid)?;
    assert_eq!(fields.player_fields().player_field_inv(149)?, Some(guid));
    assert!(fields.player_fields().player_field_inv(150).is_err());

    fields
        .player_fields_mut()
        .set_player_explored_zones_1(127, [0x11, 0x22, 0x33, 0x44])?;
    assert_eq!(
        fields.player_fields().player_explored_zones_1(127)?,
        Some([0x11, 0x22, 0x33, 0x44])
    );
    assert!(fields.player_fields().player_explored_zones_1(128).is_err());

    fields
        .player_fields_mut()
        .set_player_buyback_price(11, -123_456)?;
    assert_eq!(
        fields.player_fields().player_buyback_price(11)?,
        Some(-123_456)
    );
    assert!(fields.player_fields().player_buyback_price(12).is_err());

    fields.corpse_fields_mut().set_corpse_item(18, 0x1234)?;
    assert_eq!(fields.corpse_fields().corpse_item(18)?, Some(0x1234));
    assert!(fields.corpse_fields().corpse_item(19).is_err());
    Ok(())
}

#[test]
fn packed_accessors_preserve_neighbor_word_and_exact_wire_bytes() -> TestResult {
    let expected = fixture(include_str!("fixtures/spec_025/packed-neighbor.hex"))?;
    let mut fields = UpdateFields::new();
    fields
        .item_fields_mut()
        .set_item_enchantment_1_3([0x3344, 0x1122])?;
    fields
        .item_fields_mut()
        .set_item_enchantment_2_1(0, i32::from_le_bytes(0x5566_7788_u32.to_le_bytes()))?;
    assert_eq!(fields.encode_values()?, expected);
    assert_eq!(
        fields.item_fields().item_enchantment_1_3(),
        Some([0x3344, 0x1122])
    );
    assert_eq!(
        fields.item_fields().item_enchantment_2_1(0)?,
        Some(i32::from_le_bytes(0x5566_7788_u32.to_le_bytes()))
    );
    Ok(())
}

#[test]
fn player_struct_records_and_bytes2_are_lossless() -> TestResult {
    let mut fields = UpdateFields::new();
    let visible = VisibleItemValue {
        entry_id: 0x1122_3344,
        enchantments: [0x7788, 0x5566],
    };
    let mut visible_fixture_fields = UpdateFields::new();
    visible_fixture_fields
        .player_fields_mut()
        .set_player_visible_item(0, visible)?;
    assert_eq!(
        visible_fixture_fields.encode_values()?,
        fixture(include_str!("fixtures/spec_025/visible-item.hex"))?
    );
    fields
        .player_fields_mut()
        .set_player_visible_item(18, visible)?;
    assert_eq!(
        fields.player_fields().player_visible_item(18)?,
        Some(visible)
    );
    assert_eq!(fields.get(FieldIndex::new(319)?), Some(0x1122_3344));
    assert_eq!(fields.get(FieldIndex::new(320)?), Some(0x5566_7788));
    assert!(fields.player_fields().player_visible_item(19).is_err());

    let skill = SkillInfoValue {
        skill: 0x1234,
        skill_step: 0x5678,
        minimum: 0x9abc,
        maximum: 0xdef0,
        permanent_bonus: 0x1357,
        temporary_bonus: 0x2468,
    };
    let mut skill_fixture_fields = UpdateFields::new();
    skill_fixture_fields
        .player_fields_mut()
        .set_player_skill_info(0, skill)?;
    assert_eq!(
        skill_fixture_fields.encode_values()?,
        fixture(include_str!("fixtures/spec_025/skill-info.hex"))?
    );
    fields
        .player_fields_mut()
        .set_player_skill_info(127, skill)?;
    assert_eq!(fields.player_fields().player_skill_info(127)?, Some(skill));
    assert_eq!(fields.get(FieldIndex::new(1017)?), Some(0x5678_1234));
    assert_eq!(fields.get(FieldIndex::new(1018)?), Some(0xdef0_9abc));
    assert_eq!(fields.get(FieldIndex::new(1019)?), Some(0x2468_1357));
    assert!(fields.player_fields().player_skill_info(128).is_err());

    fields
        .player_fields_mut()
        .set_player_field_bytes2([0x11, 0x22, 0x33, 0x44])?;
    assert_eq!(
        fields.player_fields().player_field_bytes2(),
        Some([0x11, 0x22, 0x33, 0x44])
    );
    assert_eq!(fields.get(FieldIndex::new(1229)?), Some(0x4433_2211));

    let mut partial = UpdateFields::new();
    partial.set(FieldIndex::new(283)?, 0x1122_3344)?;
    assert!(matches!(
        partial.player_fields().player_visible_item(0),
        Err(UpdateFieldError::PartialField {
            expected_words: 2,
            present_words: 1,
            ..
        })
    ));
    partial.set(FieldIndex::new(636)?, 0x5678_1234)?;
    assert!(matches!(
        partial.player_fields().player_skill_info(0),
        Err(UpdateFieldError::PartialField {
            expected_words: 3,
            present_words: 1,
            ..
        })
    ));
    Ok(())
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic_and_successes_have_valid_consumption(
        input in collection::vec(any::<u8>(), 0..=33_700)
    ) {
        if let Ok((fields, consumed)) = UpdateFields::decode_values_prefix(&input) {
            prop_assert!(consumed <= input.len());
            let encoded = fields.encode_values();
            prop_assert!(encoded.is_ok());
            let encoded = encoded.expect("successful encoding");
            let decoded = UpdateFields::decode_values(&encoded);
            prop_assert!(decoded.is_ok());
            prop_assert!(fields.iter().all(|(index, _)| index.value() <= 1_343));
            prop_assert_eq!(decoded.expect("successful decoding"), fields);
        }
    }
}
