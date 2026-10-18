//! Public byte fixtures and malformed-input tests for SPEC-026 object updates.

use proptest::collection;
use proptest::prelude::any;
use proptest::prop_assert_eq;
use proptest::proptest;
use wrath_protocol::types::{F32Bits, Guid, Vector3, Vector4};
use wrath_protocol::world::messages::object_update::{
    CreateSpline, CreateSplineFacing, CreateSplineFields, LivingMovement, MovementBlock,
    MovementBlockBody, MovementBlockFields, MovementRates, ObjectUpdateError, SmsgDestroyObject,
    SmsgUpdateObject, UpdateFlags, UpdateRecord, VehicleUpdate,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoFields,
    TransportMovement,
};
use wrath_protocol::world::update::fields::{FieldIndex, UpdateFieldError, UpdateFields};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16))
        .collect()
}

fn f(bits: u32) -> F32Bits {
    F32Bits::from_bits(bits)
}

fn vector3(words: [u32; 3]) -> Vector3 {
    Vector3::new(words.map(F32Bits::from_bits))
}

fn vector4(words: [u32; 4]) -> Vector4 {
    Vector4::new(words.map(F32Bits::from_bits))
}

fn rates(words: [u32; 9]) -> MovementRates {
    MovementRates::new(words.map(F32Bits::from_bits))
}

fn base_info(flags: u32) -> Result<MovementInfo, Box<dyn std::error::Error>> {
    Ok(MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(flags),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: vector4([0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000]),
        transport: None,
        pitch: None,
        fall_time: 0x40a0_0000,
        jump: None,
        spline_elevation: None,
    })?)
}

fn info_with_fall_time(
    flags: u32,
    fall_time: u32,
) -> Result<MovementInfo, Box<dyn std::error::Error>> {
    Ok(MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(flags),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: vector4([0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000]),
        transport: None,
        pitch: None,
        fall_time,
        jump: None,
        spline_elevation: None,
    })?)
}

fn empty_movement_block(flags: u16) -> Result<MovementBlock, ObjectUpdateError> {
    MovementBlock::try_new(MovementBlockFields {
        flags: UpdateFlags::from_bits(flags),
        body: MovementBlockBody::None,
        raw_word_0008: None,
        raw_word_0010: None,
        attacking_target: None,
        transport_progress_ms: None,
        vehicle: None,
        rotation: None,
    })
}

fn fixture_spline(
    flags: u32,
    facing: Option<CreateSplineFacing>,
    effect_start_time_bits: u32,
    nodes: Vec<Vector3>,
) -> Result<CreateSpline, ObjectUpdateError> {
    CreateSpline::try_new(CreateSplineFields {
        flags,
        facing,
        time_passed: 0x1122_3344,
        duration: 0x5566_7788,
        id: 0x99aa_bbcc,
        duration_mod: f(0x3fa0_0000),
        duration_mod_next: f(0x4020_0000),
        vertical_acceleration: f(0x4070_0000),
        effect_start_time_bits,
        nodes,
        mode: 0x7e,
        final_destination: vector3([0x4160_0000, 0x4170_0000, 0x4180_0000]),
    })
}

fn effect_time_records() -> Result<Vec<UpdateRecord>, Box<dyn std::error::Error>> {
    let node = vector3([0x4130_0000, 0x4140_0000, 0x4150_0000]);
    let spline_a = fixture_spline(
        CreateSpline::FINAL_ANGLE,
        Some(CreateSplineFacing::Angle(f(0x4120_0000))),
        0x1122_3344,
        vec![node],
    )?;
    let spline_b = fixture_spline(
        CreateSpline::FINAL_ANGLE,
        Some(CreateSplineFacing::Angle(f(0x4120_0000))),
        0xf123_4567,
        vec![node],
    )?;
    let movement_a = LivingMovement::try_new(
        base_info(MovementFlags::SPLINE_ENABLED.bits())?,
        rates([
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
            0x4100_0000,
            0x4110_0000,
        ]),
        Some(spline_a),
    )?;
    let movement_b = LivingMovement::try_new(
        base_info(MovementFlags::SPLINE_ENABLED.bits())?,
        rates([
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
            0x4100_0000,
            0x4110_0000,
        ]),
        Some(spline_b),
    )?;
    let block_a = MovementBlock::try_new(MovementBlockFields {
        flags: UpdateFlags::from_bits(UpdateFlags::LIVING),
        body: MovementBlockBody::Living(movement_a),
        raw_word_0008: None,
        raw_word_0010: None,
        attacking_target: None,
        transport_progress_ms: None,
        vehicle: None,
        rotation: None,
    })?;
    let block_b = MovementBlock::try_new(MovementBlockFields {
        flags: UpdateFlags::from_bits(UpdateFlags::LIVING),
        body: MovementBlockBody::Living(movement_b),
        raw_word_0008: None,
        raw_word_0010: None,
        attacking_target: None,
        transport_progress_ms: None,
        vehicle: None,
        rotation: None,
    })?;
    let mut values_a = UpdateFields::new();
    values_a.set(FieldIndex::new(24)?, 0xaabb_ccdd)?;
    let mut values_b = UpdateFields::new();
    values_b.set(FieldIndex::new(24)?, 0xaabb_ccdd)?;
    Ok(vec![
        UpdateRecord::CreateObject {
            guid: Guid::new(0x0100_0000_0000_0002),
            object_type: 3,
            movement: block_a,
            fields: values_a,
        },
        UpdateRecord::CreateObject2 {
            guid: Guid::new(0x0100_0000_0000_0004),
            object_type: 3,
            movement: block_b,
            fields: values_b,
        },
    ])
}

#[test]
fn values_no_type_and_partial_guid_regressions_are_raw_and_exact() -> TestResult {
    let no_type = fixture(include_str!("fixtures/spec_026/values-health.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&no_type)?;
    let [UpdateRecord::Values { guid, fields }] = decoded.records() else {
        return Err("expected one VALUES record".into());
    };
    assert_eq!(*guid, Guid::new(0x0100_0000_0000_0002));
    assert_eq!(fields.present_count(), 1);
    assert_eq!(fields.get(FieldIndex::new(24)?), Some(0x1122_3344));

    let mut independent_fields = UpdateFields::new();
    independent_fields.set(FieldIndex::new(24)?, 0x1122_3344)?;
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::Values {
        guid: Guid::new(0x0100_0000_0000_0002),
        fields: independent_fields,
    }])?;
    assert_eq!(independent.encoded_body_len()?, 17);
    assert_eq!(independent.encode_body()?, no_type);

    let partial = fixture(include_str!("fixtures/spec_026/values-partial-guid.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&partial)?;
    let [UpdateRecord::Values { guid, fields }] = decoded.records() else {
        return Err("expected one partial VALUES record".into());
    };
    assert_eq!(*guid, Guid::new(0x0100_0000_0000_0002));
    assert_eq!(fields.get(FieldIndex::new(0)?), Some(0x1122_3344));
    assert_eq!(fields.get(FieldIndex::new(2)?), Some(3));
    assert!(matches!(
        fields.get_guid(FieldIndex::new(0)?),
        Err(UpdateFieldError::PartialField { .. })
    ));
    let mut partial_fields = UpdateFields::new();
    partial_fields.set(FieldIndex::new(0)?, 0x1122_3344)?;
    partial_fields.set(FieldIndex::new(2)?, 3)?;
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::Values {
        guid: Guid::new(0x0100_0000_0000_0002),
        fields: partial_fields,
    }])?;
    assert_eq!(independent.encoded_body_len()?, 21);
    assert_eq!(independent.encode_body()?, partial);
    Ok(())
}

#[test]
fn out_of_range_prefix_counts_as_first_record_and_preserves_packed_guids() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/out-of-range-prefix.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [UpdateRecord::OutOfRangeObjects { guids }] = decoded.records() else {
        return Err("expected first-only out-of-range record".into());
    };
    assert_eq!(
        guids,
        &[
            Guid::new(0x0100_0000_0000_0002),
            Guid::new(0x0100_0000_0000_0004),
        ]
    );
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::OutOfRangeObjects {
        guids: vec![
            Guid::new(0x0100_0000_0000_0002),
            Guid::new(0x0100_0000_0000_0004),
        ],
    }])?;
    assert_eq!(independent.encoded_body_len()?, 15);
    assert_eq!(independent.encode_body()?, bytes);
    assert!(matches!(
        SmsgUpdateObject::try_new(vec![
            UpdateRecord::NearObjects { guids: Vec::new() },
            UpdateRecord::OutOfRangeObjects { guids: Vec::new() },
        ]),
        Err(ObjectUpdateError::OutOfRangeNotFirst { index: 1 })
    ));
    Ok(())
}

#[test]
fn movement_selector_has_no_update_flag_and_uses_nine_rate_words() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/movement-status.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [UpdateRecord::Movement { guid, movement }] = decoded.records() else {
        return Err("expected selector-1 MOVEMENT record".into());
    };
    assert_eq!(*guid, Guid::new(0x0100_0000_0000_0002));
    assert_eq!(movement.info().fields().flags.bits(), 0);
    assert_eq!(movement.info().fields().fall_time, 0x40a0_0000);
    assert_eq!(
        movement.rates().values(),
        &[
            f(0x3f80_0000),
            f(0x4000_0000),
            f(0x4040_0000),
            f(0x4080_0000),
            f(0x40a0_0000),
            f(0x40c0_0000),
            f(0x40e0_0000),
            f(0x4100_0000),
            f(0x4110_0000),
        ]
    );
    let independent_movement = LivingMovement::try_new(
        base_info(0)?,
        rates([
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
            0x4100_0000,
            0x4110_0000,
        ]),
        None,
    )?;
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::Movement {
        guid: Guid::new(0x0100_0000_0000_0002),
        movement: independent_movement,
    }])?;
    assert_eq!(independent.encoded_body_len()?, 74);
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn create_spline_effect_start_time_retains_integer_words() -> TestResult {
    let bytes = fixture(include_str!(
        "fixtures/spec_026/create-spline-effect-time.hex"
    ))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    assert_eq!(decoded.records().len(), 2);
    for (record, expected_time) in decoded.records().iter().zip([0x1122_3344, 0xf123_4567]) {
        let (UpdateRecord::CreateObject {
            movement: movement_block,
            ..
        }
        | UpdateRecord::CreateObject2 {
            movement: movement_block,
            ..
        }) = record
        else {
            return Err("expected create record".into());
        };
        let MovementBlockBody::Living(living) = &movement_block.fields().body else {
            return Err("expected living create body".into());
        };
        let spline = living.spline().ok_or("missing selected spline")?;
        assert_eq!(spline.fields().effect_start_time_bits, expected_time);
        let (UpdateRecord::CreateObject { fields, .. }
        | UpdateRecord::CreateObject2 { fields, .. }) = record
        else {
            return Err("expected create values".into());
        };
        assert_eq!(fields.get(FieldIndex::new(24)?), Some(0xaabb_ccdd));
        assert_eq!(spline.fields().nodes.len(), 1);
        assert_eq!(spline.fields().mode, 0x7e);
    }
    let independent = SmsgUpdateObject::try_new(effect_time_records()?)?;
    assert_eq!(independent.encoded_body_len()?, 298);
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn destroy_object_full_guid_and_nonzero_boolean_semantics() -> TestResult {
    let alive = fixture(include_str!("fixtures/spec_026/destroy-alive.hex"))?;
    let alive_value = SmsgDestroyObject::decode_body(&alive)?;
    assert_eq!(alive_value.guid(), Guid::new(0x1122_3344_5566_7788));
    assert!(!alive_value.target_died());
    let independent_alive = SmsgDestroyObject::new(Guid::new(0x1122_3344_5566_7788), false);
    assert_eq!(independent_alive.encoded_body_len(), 9);
    assert_eq!(independent_alive.encode_body()?, alive);

    let death = fixture(include_str!("fixtures/spec_026/destroy-death.hex"))?;
    let death_value = SmsgDestroyObject::decode_body(&death)?;
    assert_eq!(death_value.guid(), Guid::new(0x1122_3344_5566_7788));
    assert!(death_value.target_died());
    assert_eq!(
        SmsgDestroyObject::new(Guid::new(0x1122_3344_5566_7788), true).encode_body()?,
        death
    );
    let noncanonical = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0xfe];
    let interpreted = SmsgDestroyObject::decode_body(&noncanonical)?;
    assert!(interpreted.target_died());
    assert_eq!(
        interpreted.encode_body()?,
        [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 1]
    );
    Ok(())
}

#[test]
fn all_object_types_and_unknown_catalog_byte_round_trip() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/create-object-types.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    assert_eq!(decoded.records().len(), 8);
    for (index, record) in decoded.records().iter().enumerate() {
        let UpdateRecord::CreateObject {
            guid,
            object_type,
            movement,
            fields,
        } = record
        else {
            return Err("expected CREATE_OBJECT record".into());
        };
        assert_eq!(*guid, Guid::new(0));
        assert_eq!(usize::from(*object_type), index);
        assert_eq!(movement.fields().flags.bits(), 0);
        assert!(matches!(&movement.fields().body, MovementBlockBody::None));
        assert!(fields.is_empty());
    }
    let independent_records = (0_u8..8)
        .map(|object_type| {
            Ok(UpdateRecord::CreateObject {
                guid: Guid::new(0),
                object_type,
                movement: empty_movement_block(0)?,
                fields: UpdateFields::new(),
            })
        })
        .collect::<Result<Vec<_>, ObjectUpdateError>>()?;
    let independent = SmsgUpdateObject::try_new(independent_records)?;
    assert_eq!(independent.encoded_body_len()?, 52);
    assert_eq!(independent.encode_body()?, bytes);

    let unknown_type = fixture(include_str!("fixtures/spec_026/create-position-tails.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&unknown_type)?;
    assert!(matches!(
        decoded.records().first(),
        Some(UpdateRecord::CreateObject {
            object_type: 0xfe,
            ..
        })
    ));
    Ok(())
}

#[test]
fn create_position_precedence_and_independent_optional_tails_are_exact() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/create-position-tails.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [
        UpdateRecord::CreateObject {
            guid,
            object_type,
            movement,
            fields,
        },
    ] = decoded.records()
    else {
        return Err("expected one create record with all optional tails".into());
    };
    assert_eq!(*guid, Guid::new(0x0102_0304_0506_0708));
    assert_eq!(*object_type, 0xfe);
    let movement_fields = movement.fields();
    assert_eq!(movement_fields.flags.bits(), 0x03de);
    assert_eq!(movement_fields.raw_word_0008, Some(0xa1b2_c3d4));
    assert_eq!(movement_fields.raw_word_0010, Some(0x1020_3040));
    assert_eq!(
        movement_fields.attacking_target,
        Some(Guid::new(0x8877_6655_4433_2211))
    );
    assert_eq!(movement_fields.transport_progress_ms, Some(0x5566_7788));
    assert_eq!(
        movement_fields.vehicle,
        Some(VehicleUpdate {
            id: 0xdead_beef,
            orientation: f(0x7fc1_2345)
        })
    );
    assert_eq!(movement_fields.rotation, Some(0xf1e2_d3c4_b5a6_9788));
    let MovementBlockBody::TransportPosition {
        transport_guid,
        position,
        transport_offset,
        orientation,
        final_orientation,
    } = &movement_fields.body
    else {
        return Err("POSITION branch must win over HAS_POSITION".into());
    };
    assert_eq!(*transport_guid, Guid::new(0x8877_6655_4433_2211));
    assert_eq!(
        position.components(),
        &[f(0x1122_3344), f(0x5566_7788), f(0x99aa_bbcc)]
    );
    assert_eq!(
        transport_offset.components(),
        &[f(0xdead_beef), f(0x0123_4567), f(0x89ab_cdef)]
    );
    assert_eq!(*orientation, f(0xfedc_ba98));
    assert_eq!(*final_orientation, f(0x7654_3210));
    assert!(fields.is_empty());

    let independent_movement = MovementBlock::try_new(MovementBlockFields {
        flags: UpdateFlags::from_bits(0x03de),
        body: MovementBlockBody::TransportPosition {
            transport_guid: Guid::new(0x8877_6655_4433_2211),
            position: vector3([0x1122_3344, 0x5566_7788, 0x99aa_bbcc]),
            transport_offset: vector3([0xdead_beef, 0x0123_4567, 0x89ab_cdef]),
            orientation: f(0xfedc_ba98),
            final_orientation: f(0x7654_3210),
        },
        raw_word_0008: Some(0xa1b2_c3d4),
        raw_word_0010: Some(0x1020_3040),
        attacking_target: Some(Guid::new(0x8877_6655_4433_2211)),
        transport_progress_ms: Some(0x5566_7788),
        vehicle: Some(VehicleUpdate {
            id: 0xdead_beef,
            orientation: f(0x7fc1_2345),
        }),
        rotation: Some(0xf1e2_d3c4_b5a6_9788),
    })?;
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::CreateObject {
        guid: Guid::new(0x0102_0304_0506_0708),
        object_type: 0xfe,
        movement: independent_movement,
        fields: UpdateFields::new(),
    }])?;
    assert_eq!(independent.encoded_body_len()?, 96);
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn independently_selected_raw_create_tails_and_unknown_flags_are_exact() -> TestResult {
    let bytes = fixture(include_str!(
        "fixtures/spec_026/create-conditional-raw-tails.hex"
    ))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [
        UpdateRecord::CreateObject {
            movement: first, ..
        },
        UpdateRecord::CreateObject2 {
            movement: second, ..
        },
        UpdateRecord::CreateObject { movement: both, .. },
        UpdateRecord::CreateObject {
            object_type,
            movement: unknown,
            ..
        },
    ] = decoded.records()
    else {
        return Err("expected independent raw tails, combined tails, and unknown flags".into());
    };
    assert_eq!(first.fields().flags.bits(), UpdateFlags::RAW_WORD_0008);
    assert_eq!(first.fields().raw_word_0008, Some(0x1122_3344));
    assert_eq!(first.fields().raw_word_0010, None);
    assert_eq!(second.fields().flags.bits(), UpdateFlags::RAW_WORD_0010);
    assert_eq!(second.fields().raw_word_0008, None);
    assert_eq!(second.fields().raw_word_0010, Some(0x5566_7788));
    assert_eq!(both.fields().flags.bits(), 0x0018);
    assert_eq!(both.fields().raw_word_0008, Some(0xaabb_ccdd));
    assert_eq!(both.fields().raw_word_0010, Some(0x0102_0304));
    assert_eq!(*object_type, 0xfe);
    assert_eq!(unknown.fields().flags.bits(), 0x8000);

    let records = vec![
        UpdateRecord::CreateObject {
            guid: Guid::new(0),
            object_type: 0,
            movement: MovementBlock::try_new(MovementBlockFields {
                flags: UpdateFlags::from_bits(UpdateFlags::RAW_WORD_0008),
                body: MovementBlockBody::None,
                raw_word_0008: Some(0x1122_3344),
                raw_word_0010: None,
                attacking_target: None,
                transport_progress_ms: None,
                vehicle: None,
                rotation: None,
            })?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::CreateObject2 {
            guid: Guid::new(0),
            object_type: 1,
            movement: MovementBlock::try_new(MovementBlockFields {
                flags: UpdateFlags::from_bits(UpdateFlags::RAW_WORD_0010),
                body: MovementBlockBody::None,
                raw_word_0008: None,
                raw_word_0010: Some(0x5566_7788),
                attacking_target: None,
                transport_progress_ms: None,
                vehicle: None,
                rotation: None,
            })?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::CreateObject {
            guid: Guid::new(0),
            object_type: 2,
            movement: MovementBlock::try_new(MovementBlockFields {
                flags: UpdateFlags::from_bits(0x0018),
                body: MovementBlockBody::None,
                raw_word_0008: Some(0xaabb_ccdd),
                raw_word_0010: Some(0x0102_0304),
                attacking_target: None,
                transport_progress_ms: None,
                vehicle: None,
                rotation: None,
            })?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::CreateObject {
            guid: Guid::new(0),
            object_type: 0xfe,
            movement: MovementBlock::try_new(MovementBlockFields {
                flags: UpdateFlags::from_bits(0x8000),
                body: MovementBlockBody::None,
                raw_word_0008: None,
                raw_word_0010: None,
                attacking_target: None,
                transport_progress_ms: None,
                vehicle: None,
                rotation: None,
            })?,
            fields: UpdateFields::new(),
        },
    ];
    let independent = SmsgUpdateObject::try_new(records)?;
    assert_eq!(independent.encoded_body_len()?, 44);
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn living_body_precedes_position_flags_and_spline_facing_precedence_is_exact() -> TestResult {
    let bytes = fixture(include_str!(
        "fixtures/spec_026/create-living-precedence.hex"
    ))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [UpdateRecord::CreateObject { movement, .. }] = decoded.records() else {
        return Err("expected living body with overlapping position flags".into());
    };
    assert_eq!(movement.fields().flags.bits(), 0x0160);
    assert!(matches!(
        &movement.fields().body,
        MovementBlockBody::Living(_)
    ));
    let info = base_info(0)?;
    let living = LivingMovement::try_new(
        info,
        rates([
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
            0x4100_0000,
            0x4110_0000,
        ]),
        None,
    )?;
    let independent = SmsgUpdateObject::try_new(vec![UpdateRecord::CreateObject {
        guid: Guid::new(0),
        object_type: 0,
        movement: MovementBlock::try_new(MovementBlockFields {
            flags: UpdateFlags::from_bits(0x0160),
            body: MovementBlockBody::Living(living),
            raw_word_0008: None,
            raw_word_0010: None,
            attacking_target: None,
            transport_progress_ms: None,
            vehicle: None,
            rotation: None,
        })?,
        fields: UpdateFields::new(),
    }])?;
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn spline_facing_selector_priority_and_constructor_invariants_are_exact() -> TestResult {
    let priority_bytes = fixture(include_str!(
        "fixtures/spec_026/create-spline-facing-priority.hex"
    ))?;
    let priority = SmsgUpdateObject::decode_body(&priority_bytes)?;
    let [UpdateRecord::CreateObject { movement, .. }] = priority.records() else {
        return Err("expected combined spline-facing selectors".into());
    };
    let MovementBlockBody::Living(living) = &movement.fields().body else {
        return Err("expected living spline body".into());
    };
    let spline = living.spline().ok_or("missing selected spline")?;
    assert_eq!(spline.fields().flags, 0x0003_8000);
    assert_eq!(
        spline.fields().facing,
        Some(CreateSplineFacing::Angle(f(0x4120_0000)))
    );
    let priority_movement = LivingMovement::try_new(
        base_info(MovementFlags::SPLINE_ENABLED.bits())?,
        rates([
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
            0x4100_0000,
            0x4110_0000,
        ]),
        Some(fixture_spline(
            0x0003_8000,
            Some(CreateSplineFacing::Angle(f(0x4120_0000))),
            0xf123_4567,
            Vec::new(),
        )?),
    )?;
    let priority_message = SmsgUpdateObject::try_new(vec![UpdateRecord::CreateObject {
        guid: Guid::new(0),
        object_type: 7,
        movement: MovementBlock::try_new(MovementBlockFields {
            flags: UpdateFlags::from_bits(UpdateFlags::LIVING),
            body: MovementBlockBody::Living(priority_movement),
            raw_word_0008: None,
            raw_word_0010: None,
            attacking_target: None,
            transport_progress_ms: None,
            vehicle: None,
            rotation: None,
        })?,
        fields: UpdateFields::new(),
    }])?;
    assert_eq!(priority_message.encoded_body_len()?, 129);
    assert_eq!(priority_message.encode_body()?, priority_bytes);

    assert!(matches!(
        LivingMovement::try_new(
            base_info(0)?,
            rates([0; 9]),
            Some(fixture_spline(0, None, 0, Vec::new())?),
        ),
        Err(ObjectUpdateError::ConditionalField { .. })
    ));
    assert!(matches!(
        CreateSpline::try_new(CreateSplineFields {
            flags: CreateSpline::FINAL_ANGLE,
            facing: Some(CreateSplineFacing::Target(Guid::new(1))),
            time_passed: 0,
            duration: 0,
            id: 0,
            duration_mod: f(0),
            duration_mod_next: f(0),
            vertical_acceleration: f(0),
            effect_start_time_bits: 0,
            nodes: Vec::new(),
            mode: 0,
            final_destination: vector3([0, 0, 0]),
        }),
        Err(ObjectUpdateError::SplineFacing { .. })
    ));
    Ok(())
}

#[test]
fn mixed_record_stream_preserves_each_selector_boundary() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/mixed-records.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    assert_eq!(decoded.records().len(), 6);
    assert!(matches!(
        decoded.records().first(),
        Some(UpdateRecord::OutOfRangeObjects { .. })
    ));
    assert!(matches!(
        decoded.records().get(1),
        Some(UpdateRecord::Values { .. })
    ));
    assert!(matches!(
        decoded.records().get(2),
        Some(UpdateRecord::Movement { .. })
    ));
    assert!(matches!(
        decoded.records().get(3),
        Some(UpdateRecord::CreateObject { .. })
    ));
    assert!(matches!(
        decoded.records().get(4),
        Some(UpdateRecord::CreateObject2 { .. })
    ));
    assert!(matches!(
        decoded.records().get(5),
        Some(UpdateRecord::NearObjects { .. })
    ));

    let movement_info = MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0,
        position: vector4([0, 0, 0, 0]),
        transport: None,
        pitch: None,
        fall_time: 0,
        jump: None,
        spline_elevation: None,
    })?;
    let movement =
        LivingMovement::try_new(movement_info, rates([1, 2, 3, 4, 5, 6, 7, 8, 9]), None)?;
    let independent = SmsgUpdateObject::try_new(vec![
        UpdateRecord::OutOfRangeObjects {
            guids: vec![Guid::new(0)],
        },
        UpdateRecord::Values {
            guid: Guid::new(0),
            fields: UpdateFields::new(),
        },
        UpdateRecord::Movement {
            guid: Guid::new(0),
            movement,
        },
        UpdateRecord::CreateObject {
            guid: Guid::new(0),
            object_type: 1,
            movement: empty_movement_block(0)?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::CreateObject2 {
            guid: Guid::new(0),
            object_type: 2,
            movement: empty_movement_block(0)?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::NearObjects {
            guids: vec![Guid::new(0), Guid::new(0x0100_0000_0000_0002)],
        },
    ])?;
    assert_eq!(independent.encoded_body_len()?, 102);
    assert_eq!(independent.encode_body()?, bytes);
    Ok(())
}

#[test]
fn create_stationary_branch_and_spline_facing_variants_are_exact() -> TestResult {
    let stationary = fixture(include_str!("fixtures/spec_026/create-stationary.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&stationary)?;
    let [
        UpdateRecord::CreateObject2 {
            guid,
            object_type,
            movement,
            ..
        },
    ] = decoded.records()
    else {
        return Err("expected CREATE_OBJECT2 stationary body".into());
    };
    assert_eq!(*guid, Guid::new(0x8877_6655_4433_2211));
    assert_eq!(*object_type, 6);
    assert_eq!(movement.fields().flags.bits(), UpdateFlags::HAS_POSITION);
    let MovementBlockBody::Position(position) = &movement.fields().body else {
        return Err("expected stationary Vector4 position".into());
    };
    assert_eq!(
        position.components(),
        &[
            f(0x4433_2211),
            f(0x8877_6655),
            f(0xccbb_aa99),
            f(0x00ff_eedd),
        ]
    );
    let stationary_message = SmsgUpdateObject::try_new(vec![UpdateRecord::CreateObject2 {
        guid: Guid::new(0x8877_6655_4433_2211),
        object_type: 6,
        movement: MovementBlock::try_new(MovementBlockFields {
            flags: UpdateFlags::from_bits(UpdateFlags::HAS_POSITION),
            body: MovementBlockBody::Position(vector4([
                0x4433_2211,
                0x8877_6655,
                0xccbb_aa99,
                0x00ff_eedd,
            ])),
            raw_word_0008: None,
            raw_word_0010: None,
            attacking_target: None,
            transport_progress_ms: None,
            vehicle: None,
            rotation: None,
        })?,
        fields: UpdateFields::new(),
    }])?;
    assert_eq!(stationary_message.encoded_body_len()?, 34);
    assert_eq!(stationary_message.encode_body()?, stationary);
    Ok(())
}

#[test]
fn create_spline_target_and_point_facing_bodies_are_exact() -> TestResult {
    let facing_bytes = fixture(include_str!("fixtures/spec_026/spline-facing-variants.hex"))?;
    let facing = SmsgUpdateObject::decode_body(&facing_bytes)?;
    let [
        UpdateRecord::CreateObject {
            movement: target_block,
            ..
        },
        UpdateRecord::CreateObject2 {
            movement: point_block,
            ..
        },
    ] = facing.records()
    else {
        return Err("expected target and point create spline records".into());
    };
    let MovementBlockBody::Living(target_living) = &target_block.fields().body else {
        return Err("expected living target spline".into());
    };
    let target_spline = target_living.spline().ok_or("missing target spline")?;
    assert_eq!(
        target_spline.fields().facing,
        Some(CreateSplineFacing::Target(Guid::new(0x8877_6655_4433_2211)))
    );
    let MovementBlockBody::Living(point_living) = &point_block.fields().body else {
        return Err("expected living point spline".into());
    };
    let point_spline = point_living.spline().ok_or("missing point spline")?;
    assert_eq!(
        point_spline.fields().facing,
        Some(CreateSplineFacing::Point(vector3([
            0x4120_0000,
            0xc248_0000,
            0x3f80_0000
        ])))
    );
    let spline_rates = rates([21, 22, 23, 24, 25, 26, 27, 28, 29]);
    let target_movement = LivingMovement::try_new(
        info_with_fall_time(MovementFlags::SPLINE_ENABLED.bits(), 0xf123_4567)?,
        spline_rates,
        Some(fixture_spline(
            CreateSpline::FINAL_TARGET,
            Some(CreateSplineFacing::Target(Guid::new(0x8877_6655_4433_2211))),
            0xf123_4567,
            Vec::new(),
        )?),
    )?;
    let point_movement = LivingMovement::try_new(
        info_with_fall_time(MovementFlags::SPLINE_ENABLED.bits(), 0xf123_4567)?,
        spline_rates,
        Some(fixture_spline(
            CreateSpline::FINAL_POINT,
            Some(CreateSplineFacing::Point(vector3([
                0x4120_0000,
                0xc248_0000,
                0x3f80_0000,
            ]))),
            0xf123_4567,
            Vec::new(),
        )?),
    )?;
    let create_living = |movement| {
        MovementBlock::try_new(MovementBlockFields {
            flags: UpdateFlags::from_bits(UpdateFlags::LIVING),
            body: MovementBlockBody::Living(movement),
            raw_word_0008: None,
            raw_word_0010: None,
            attacking_target: None,
            transport_progress_ms: None,
            vehicle: None,
            rotation: None,
        })
    };
    let facing_message = SmsgUpdateObject::try_new(vec![
        UpdateRecord::CreateObject {
            guid: Guid::new(0x102),
            object_type: 5,
            movement: create_living(target_movement)?,
            fields: UpdateFields::new(),
        },
        UpdateRecord::CreateObject2 {
            guid: Guid::new(0x103),
            object_type: 6,
            movement: create_living(point_movement)?,
            fields: UpdateFields::new(),
        },
    ])?;
    assert_eq!(facing_message.encoded_body_len()?, 270);
    assert_eq!(facing_message.encode_body()?, facing_bytes);
    Ok(())
}

#[test]
fn movement_info_conditionals_flow_through_selector_one() -> TestResult {
    let bytes = fixture(include_str!("fixtures/spec_026/movement-conditionals.hex"))?;
    let decoded = SmsgUpdateObject::decode_body(&bytes)?;
    let [UpdateRecord::Movement { guid, movement }] = decoded.records() else {
        return Err("expected selector-1 conditional movement".into());
    };
    assert_eq!(*guid, Guid::new(0x0102_0304_0506_0708));
    let info = movement.info().fields();
    assert_eq!(info.flags.bits(), 0x0c20_1200);
    assert_eq!(info.extra_flags.bits(), 0x0400);
    assert_eq!(info.fall_time, 0xf123_4567);
    assert_eq!(info.pitch, Some(f(15)));
    assert_eq!(info.spline_elevation, Some(f(20)));
    let transport = info.transport.ok_or("missing movement transport")?;
    assert_eq!(transport.guid(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(transport.time(), 13);
    assert_eq!(transport.seat(), 0xfe);
    assert_eq!(transport.time2(), Some(14));
    assert_eq!(
        info.jump,
        Some(JumpMovement::new(f(16), f(17), f(18), f(19)))
    );
    assert_eq!(
        movement.rates().values(),
        &[
            f(21),
            f(22),
            f(23),
            f(24),
            f(25),
            f(26),
            f(27),
            f(28),
            f(29),
        ]
    );
    let spline = movement.spline().ok_or("missing selected create spline")?;
    assert_eq!(spline.fields().effect_start_time_bits, 0x89ab_cdef);
    assert_eq!(spline.fields().nodes.len(), 0);
    assert_eq!(movement.encoded_len()?, bytes.len() - 14);
    let expected_info = MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0x0c20_1200),
        extra_flags: ExtraMovementFlags::from_bits(0x0400),
        timestamp: 0x1122_3344,
        position: vector4([0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000]),
        transport: Some(TransportMovement::new(
            Guid::new(0x0102_0304_0506_0708),
            vector4([0x4110_0000, 0x4120_0000, 0x4130_0000, 0x4140_0000]),
            13,
            0xfe,
            Some(14),
        )),
        pitch: Some(f(15)),
        fall_time: 0xf123_4567,
        jump: Some(JumpMovement::new(f(16), f(17), f(18), f(19))),
        spline_elevation: Some(f(20)),
    })?;
    let expected_movement = LivingMovement::try_new(
        expected_info,
        rates([
            f(21).bits(),
            f(22).bits(),
            f(23).bits(),
            f(24).bits(),
            f(25).bits(),
            f(26).bits(),
            f(27).bits(),
            f(28).bits(),
            f(29).bits(),
        ]),
        Some(fixture_spline(0, None, 0x89ab_cdef, Vec::new())?),
    )?;
    let update = SmsgUpdateObject::try_new(vec![UpdateRecord::Movement {
        guid: Guid::new(0x0102_0304_0506_0708),
        movement: expected_movement,
    }])?;
    assert_eq!(update.encoded_body_len()?, 187);
    assert_eq!(update.encode_body()?, bytes);
    Ok(())
}

#[test]
fn selector_unknown_count_conflict_second_out_of_range_and_trailing_are_typed() -> TestResult {
    assert!(matches!(
        empty_movement_block(UpdateFlags::LIVING),
        Err(ObjectUpdateError::InvalidUpdateBody { .. })
    ));
    assert!(matches!(
        empty_movement_block(UpdateFlags::RAW_WORD_0008),
        Err(ObjectUpdateError::ConditionalField { .. })
    ));
    assert!(matches!(
        SmsgUpdateObject::decode_body(&[1, 0, 0, 0, 6]),
        Err(ObjectUpdateError::UnknownUpdateType { value: 6 })
    ));
    assert!(matches!(
        SmsgUpdateObject::decode_body(&[2, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0]),
        Err(ObjectUpdateError::OutOfRangeNotFirst { index: 1 })
    ));
    assert!(matches!(
        SmsgUpdateObject::decode_body(&[0xff, 0xff, 0xff, 0xff]),
        Err(ObjectUpdateError::Read(_))
    ));
    assert!(matches!(
        SmsgUpdateObject::decode_body(&[1, 0, 0, 0, 4, 0xff, 0xff, 0xff, 0xff]),
        Err(ObjectUpdateError::Read(_))
    ));
    assert!(matches!(
        SmsgUpdateObject::decode_body(&[0, 0, 0, 0, 1]),
        Err(ObjectUpdateError::Read(_))
    ));
    let empty = SmsgUpdateObject::decode_body(&[0, 0, 0, 0])?;
    assert_eq!(empty.encoded_body_len()?, 4);
    assert_eq!(empty.encode_body()?, [0, 0, 0, 0]);
    assert!(SmsgDestroyObject::decode_body(&[0; 10]).is_err());
    Ok(())
}

#[test]
fn maximum_nested_spline_node_count_truncates_before_allocation() -> TestResult {
    let body = fixture(include_str!(
        "fixtures/spec_026/spline-node-count-u32-max-truncated.hex"
    ))?;
    assert_eq!(body.len(), 108);
    assert_eq!(body.get(104..), Some(&[0xff; 4][..]));
    let expected_needed = usize::try_from(u32::MAX)
        .ok()
        .and_then(|count| count.checked_mul(Vector3::ENCODED_LEN))
        .and_then(|node_bytes| node_bytes.checked_add(13));
    let result = SmsgUpdateObject::decode_body(&body);
    match expected_needed {
        Some(expected_needed) => assert!(
            matches!(
                &result,
                Err(ObjectUpdateError::Read(
                    wrath_protocol::codec::ReadError::Truncated {
                        offset: 108,
                        needed,
                        remaining: 0,
                    }
                )) if *needed == expected_needed
            ),
            "{result:?}; expected required region {expected_needed}"
        ),
        None => assert!(matches!(
            result,
            Err(ObjectUpdateError::Read(
                wrath_protocol::codec::ReadError::LengthOverflow { .. }
            ))
        )),
    }
    Ok(())
}

#[test]
fn every_strict_fixture_prefix_truncates_and_every_append_is_trailing() -> TestResult {
    let bodies = [
        fixture(include_str!("fixtures/spec_026/values-health.hex"))?,
        fixture(include_str!("fixtures/spec_026/values-partial-guid.hex"))?,
        fixture(include_str!("fixtures/spec_026/out-of-range-prefix.hex"))?,
        fixture(include_str!("fixtures/spec_026/movement-status.hex"))?,
        fixture(include_str!(
            "fixtures/spec_026/create-spline-effect-time.hex"
        ))?,
        fixture(include_str!("fixtures/spec_026/create-object-types.hex"))?,
        fixture(include_str!("fixtures/spec_026/create-position-tails.hex"))?,
        fixture(include_str!("fixtures/spec_026/create-stationary.hex"))?,
        fixture(include_str!("fixtures/spec_026/movement-conditionals.hex"))?,
        fixture(include_str!("fixtures/spec_026/spline-facing-variants.hex"))?,
        fixture(include_str!(
            "fixtures/spec_026/create-conditional-raw-tails.hex"
        ))?,
        fixture(include_str!(
            "fixtures/spec_026/create-living-precedence.hex"
        ))?,
        fixture(include_str!(
            "fixtures/spec_026/create-spline-facing-priority.hex"
        ))?,
        fixture(include_str!("fixtures/spec_026/mixed-records.hex"))?,
    ];
    for body in &bodies {
        for end in 0..body.len() {
            let prefix = body.get(..end).ok_or("fixture prefix boundary")?;
            assert!(
                SmsgUpdateObject::decode_body(prefix).is_err(),
                "prefix length {end}"
            );
        }
        let mut trailing = body.clone();
        trailing.push(0xff);
        assert!(matches!(
            SmsgUpdateObject::decode_body(&trailing),
            Err(ObjectUpdateError::Read(_))
        ));
    }
    for bytes in [
        fixture(include_str!("fixtures/spec_026/destroy-alive.hex"))?,
        fixture(include_str!("fixtures/spec_026/destroy-death.hex"))?,
    ] {
        for end in 0..bytes.len() {
            assert!(
                SmsgDestroyObject::decode_body(bytes.get(..end).ok_or("destroy prefix")?).is_err()
            );
        }
        let mut trailing = bytes;
        trailing.push(0xff);
        assert!(matches!(
            SmsgDestroyObject::decode_body(&trailing),
            Err(ObjectUpdateError::Read(_))
        ));
    }
    Ok(())
}

proptest! {
    #[test]
    fn arbitrary_update_and_destroy_bodies_never_panic(input in collection::vec(any::<u8>(), 0..512)) {
        let _update_result = SmsgUpdateObject::decode_body(&input);
        let _destroy_result = SmsgDestroyObject::decode_body(&input);
    }

    #[test]
    fn packed_guid_lists_round_trip_canonical(guid_values in collection::vec(any::<u64>(), 0..32)) {
        let records = vec![UpdateRecord::NearObjects {
            guids: guid_values.iter().copied().map(Guid::new).collect(),
        }];
        let message = SmsgUpdateObject::try_new(records).expect("valid near-object fixture");
        let encoded = message.encode_body().expect("near-object encoding succeeds");
        let decoded = SmsgUpdateObject::decode_body(&encoded).expect("near-object decoding succeeds");
        prop_assert_eq!(&decoded, &message);
        prop_assert_eq!(message.encoded_body_len().expect("length fits"), encoded.len());
    }

    #[test]
    fn destroy_object_round_trips_arbitrary_guid_and_boolean(guid in any::<u64>(), died in any::<bool>()) {
        let message = SmsgDestroyObject::new(Guid::new(guid), died);
        let encoded = message.encode_body().expect("destroy encoding succeeds");
        let decoded = SmsgDestroyObject::decode_body(&encoded).expect("destroy decoding succeeds");
        prop_assert_eq!(decoded, message);
        prop_assert_eq!(message.encoded_body_len(), encoded.len());
    }
}
