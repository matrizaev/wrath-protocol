//! SPEC-031 provisional SPEC-070 spell-state body regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError};
use wrath_protocol::world::messages::spell_state::{
    AuraDuration, AuraUpdate, AuraUpdateFields, AuraUpdateFlags, SmsgAuraUpdateAll,
    SmsgClearTarget, SmsgSpellCooldown, SpellCooldownEntry, SpellStateError,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_truncated(error: &SpellStateError) -> bool {
    matches!(
        error,
        SpellStateError::Read(ReadError::Truncated { .. })
            | SpellStateError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture cut points and record boundaries are checked against exact literals"
)]
fn assert_cooldown_prefixes(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        let remaining_after_header = end.saturating_sub(9);
        let is_record_boundary = end >= 9 && remaining_after_header % 8 == 0;
        if is_record_boundary {
            let decoded = SmsgSpellCooldown::decode_body(prefix).unwrap();
            assert_eq!(decoded.encoded_body_len().unwrap(), end);
        } else {
            assert!(
                SmsgSpellCooldown::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "prefix {end}"
            );
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "aura fixture boundaries are frozen from the independent record table"
)]
fn assert_aura_prefixes(bytes: &[u8], valid_ends: &[usize]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        if valid_ends.contains(&end) {
            let decoded = SmsgAuraUpdateAll::decode_body(prefix).unwrap();
            assert_eq!(decoded.encoded_body_len().unwrap(), end);
        } else {
            assert!(
                SmsgAuraUpdateAll::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "prefix {end}"
            );
        }
    }
}

#[test]
fn selected_spell_state_opcodes_keep_wire_values() {
    assert_eq!(SmsgSpellCooldown::OPCODE, 0x0134);
    assert_eq!(SmsgClearTarget::OPCODE, 0x03BF);
    assert_eq!(SmsgAuraUpdateAll::OPCODE, 0x0495);
}

#[test]
fn cooldown_empty_and_multiple_entries_match_independent_literals() {
    let empty_bytes = fixture(include_str!("fixtures/spec_031/spell-cooldown-empty.hex"));
    let empty = SmsgSpellCooldown::new(Guid::new(0x8877_6655_4433_2211), 0xA5, Vec::new());
    let decoded_empty = SmsgSpellCooldown::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty, empty);
    assert_eq!(decoded_empty.flags(), 0xA5);
    assert_eq!(decoded_empty.cooldowns(), []);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), 9);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);
    assert_cooldown_prefixes(&empty_bytes);

    let bytes = fixture(include_str!("fixtures/spec_031/spell-cooldown-two.hex"));
    let expected = SmsgSpellCooldown::new(
        Guid::new(0x0102_0304_0506_0708),
        0xFD,
        vec![
            SpellCooldownEntry::new(0x1122_3344, 0x5566_7788),
            SpellCooldownEntry::new(0x99AA_BBCC, 0xDDEE_FF00),
        ],
    );
    let decoded = SmsgSpellCooldown::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.cooldowns()[0].spell_id(), 0x1122_3344);
    assert_eq!(decoded.cooldowns()[1].cooldown_ms(), 0xDDEE_FF00);
    assert_eq!(decoded.encoded_body_len().unwrap(), 25);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_cooldown_prefixes(&bytes);
}

#[test]
fn cooldown_remainder_must_be_whole_entry_and_lists_have_no_count_cap() {
    let mut partial = fixture(include_str!("fixtures/spec_031/spell-cooldown-two.hex"));
    partial.pop();
    assert!(matches!(
        SmsgSpellCooldown::decode_body(&partial),
        Err(SpellStateError::Read(ReadError::Truncated {
            offset: 17,
            needed: 8,
            remaining: 7
        }))
    ));

    let entries = vec![SpellCooldownEntry::new(u32::MAX, 0x8000_0001); 256];
    let value = SmsgSpellCooldown::new(Guid::new(u64::MAX), 0xFF, entries);
    let bytes = value.encode_body().unwrap();
    assert_eq!(value.encoded_body_len().unwrap(), 9 + 256 * 8);
    assert_eq!(SmsgSpellCooldown::decode_body(&bytes).unwrap(), value);
}

#[test]
fn aura_update_mixed_records_match_native_removal_and_flag_contract() {
    let bytes = fixture(include_str!("fixtures/spec_031/aura-update-all-mixed.hex"));
    let no_caster = AuraUpdateFields::try_new(
        0x1122_3344,
        AuraUpdateFlags::from_bits(0x88),
        0xFF,
        0,
        None,
        None,
    )
    .unwrap();
    let caster_with_duration = AuraUpdateFields::try_new(
        0xAABB_CCDD,
        AuraUpdateFlags::from_bits(0xA0),
        0x7F,
        0xFE,
        Some(Guid::new(0x0100_0000_0000_0000)),
        Some(AuraDuration::new(0x8000_0001, 0xFEDC_BA98)),
    )
    .unwrap();
    let zero_caster = AuraUpdateFields::try_new(
        0x0102_0304,
        AuraUpdateFlags::from_bits(0),
        0,
        7,
        Some(Guid::new(0)),
        None,
    )
    .unwrap();
    let expected = SmsgAuraUpdateAll::new(
        Guid::new(0x0100_0000_0000_0000),
        vec![
            AuraUpdate::removed(0xFE),
            AuraUpdate::active(2, no_caster),
            AuraUpdate::active(7, caster_with_duration),
            AuraUpdate::active(0xFF, zero_caster),
        ],
    );
    let decoded = SmsgAuraUpdateAll::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.updates().len(), 4);
    assert_eq!(decoded.updates()[0].spell_id(), None);
    assert_eq!(decoded.updates()[1].fields().unwrap().flags().bits(), 0x88);
    assert_eq!(
        decoded.updates()[2].fields().unwrap().caster(),
        Some(Guid::new(0x0100_0000_0000_0000))
    );
    assert_eq!(decoded.encoded_body_len().unwrap(), 42);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_aura_prefixes(&bytes, &[2, 7, 15, 33]);
}

#[test]
fn aura_update_constructors_enforce_removal_and_conditional_invariants() {
    assert!(matches!(
        AuraUpdateFields::try_new(0, AuraUpdateFlags::from_bits(0x08), 1, 1, None, None),
        Err(SpellStateError::ZeroActiveAuraSpell)
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(1, AuraUpdateFlags::from_bits(0), 1, 1, None, None),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "caster",
            expected: true,
            present: false,
            ..
        })
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(1, AuraUpdateFlags::from_bits(0x20), 1, 1, None, None),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "caster",
            ..
        })
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(
            1,
            AuraUpdateFlags::from_bits(0x08),
            1,
            1,
            None,
            Some(AuraDuration::new(0, 0))
        ),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "duration",
            ..
        })
    ));
}

#[test]
fn aura_snapshot_accepts_zero_records_and_unprefixed_long_lists() {
    let empty_bytes = fixture("00");
    let empty = SmsgAuraUpdateAll::new(Guid::new(0), Vec::new());
    let decoded_empty = SmsgAuraUpdateAll::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty, empty);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);

    let value = SmsgAuraUpdateAll::new(Guid::new(0), vec![AuraUpdate::removed(0xFE); 256]);
    let bytes = value.encode_body().unwrap();
    assert_eq!(value.encoded_body_len().unwrap(), 1 + 5 * 256);
    assert_eq!(SmsgAuraUpdateAll::decode_body(&bytes).unwrap(), value);
}

#[test]
fn clear_target_uses_exact_full_guid_body() {
    let bytes = fixture(include_str!("fixtures/spec_031/clear-target.hex"));
    let expected = SmsgClearTarget::new(Guid::new(0x8877_6655_4433_2211));
    let decoded = SmsgClearTarget::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.target().value(), 0x8877_6655_4433_2211);
    assert_eq!(decoded.encoded_body_len(), 8);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(is_truncated(
            &SmsgClearTarget::decode_body(&bytes[..end]).unwrap_err()
        ));
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgClearTarget::decode_body(&trailing),
        Err(SpellStateError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_spell_state_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..1024)) {
        if let Ok(value) = SmsgSpellCooldown::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellCooldown::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgAuraUpdateAll::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgAuraUpdateAll::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgClearTarget::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgClearTarget::decode_body(&encoded).unwrap(), value);
        }
    }
}
