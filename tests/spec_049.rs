//! SPEC-071 provisional SPEC-049 pet-message body tests.

use std::num::NonZeroU8;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, Vector3, WireCString};
use wrath_protocol::world::messages::pet::{
    CmsgPetAbandon, CmsgPetAction, CmsgPetCancelAura, CmsgPetNameQuery, CmsgPetRename,
    CmsgPetSetAction, CmsgPetSpellAutocast, CmsgPetStopAttack, CmsgRequestPetInfo,
    PetActionBarUpdate, PetError, PetNameDeclinedNames, PetSpellActionBars, PetSpellCooldown,
    SmsgPetActionFeedback, SmsgPetActionSound, SmsgPetBroken, SmsgPetDismissSound, SmsgPetGodMode,
    SmsgPetGuids, SmsgPetLearnedSpell, SmsgPetMode, SmsgPetNameInvalid, SmsgPetNameQueryResponse,
    SmsgPetRenameable, SmsgPetSpells, SmsgPetUnlearnedSpell,
};
use wrath_protocol::world::opcode::{
    CodecStatus, ServerOpcode, opcode_info, resolve_server_opcode,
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

#[test]
fn pet_godmode_codec_is_catalog_available() {
    let info = opcode_info(0x001D).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x001D)).unwrap(),
        info
    );
}

#[test]
fn unimplemented_pet_controls_are_reviewed_catalog_only_for_build_12340() {
    for opcode in [0x001C, 0x0274, 0x047B] {
        assert_eq!(
            opcode_info(opcode).unwrap().codec_status(),
            CodecStatus::Unimplemented,
            "opcode {opcode:#06X}"
        );
    }
}

#[test]
fn pet_godmode_preserves_native_raw_octet() {
    for (label, literal, value) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-godmode-zero.hex"),
            0,
        ),
        (
            "nonzero branch",
            include_str!("fixtures/spec_049/pet-godmode-raw.hex"),
            2,
        ),
        (
            "maximum raw octet",
            include_str!("fixtures/spec_049/pet-godmode-max.hex"),
            u8::MAX,
        ),
    ] {
        let bytes = fixture(literal);
        let expected = SmsgPetGodMode::new(value);
        let decoded = SmsgPetGodMode::decode_body(&bytes).unwrap();

        assert_eq!(SmsgPetGodMode::OPCODE, 0x001D, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.value(), value, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert!(matches!(
            SmsgPetGodMode::decode_body(&[]),
            Err(PetError::Read(ReadError::Truncated { .. }))
        ));
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(matches!(
            SmsgPetGodMode::decode_body(&trailing),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_broken_matches_independent_empty_body_literal() {
    let bytes = include_bytes!("fixtures/spec_049/smsg-pet-broken-empty.hex");
    let expected = SmsgPetBroken::new();
    let decoded = SmsgPetBroken::decode_body(bytes).unwrap();

    assert_eq!(SmsgPetBroken::OPCODE, 0x02AF);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert!(matches!(
        SmsgPetBroken::decode_body(&[0xEE]),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn request_pet_info_matches_native_empty_body_literal() {
    let bytes = include_bytes!("fixtures/spec_049/cmsg-request-pet-info-empty.hex");
    let expected = CmsgRequestPetInfo::new();
    let decoded = CmsgRequestPetInfo::decode_body(bytes).unwrap();

    assert_eq!(CmsgRequestPetInfo::OPCODE, 0x0279);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgRequestPetInfo::decode_body(&[0xEE]),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_action_sound_matches_independent_full_guid_and_reason_literals() {
    for (name, text, reason) in [
        (
            "special",
            include_str!("fixtures/spec_049/pet-action-sound-special.hex"),
            0,
        ),
        (
            "attack",
            include_str!("fixtures/spec_049/pet-action-sound-attack.hex"),
            1,
        ),
        (
            "unknown",
            include_str!("fixtures/spec_049/pet-action-sound-raw.hex"),
            0x1234_5678,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetActionSound::new(Guid::new(0x8877_6655_4433_2211), reason);
        let decoded = SmsgPetActionSound::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetActionSound::OPCODE, 0x0324, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), 0x8877_6655_4433_2211, "{name}");
        assert_eq!(decoded.reason(), reason, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 12, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetActionSound::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetActionSound::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_dismiss_sound_preserves_exact_position_float_words() {
    for (name, text, sound_id, position) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-dismiss-sound-zero.hex"),
            0,
            [0, 0, 0],
        ),
        (
            "float-bits",
            include_str!("fixtures/spec_049/pet-dismiss-sound-float-bits.hex"),
            0x1234_5678,
            [0x8000_0000, 0x7FC0_1234, 0x3F80_0000],
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-dismiss-sound-maximum.hex"),
            u32::MAX,
            [0xFFFF_FFFF, 0x7F80_0000, 1],
        ),
    ] {
        let bytes = fixture(text);
        let expected_position = Vector3::new(position.map(F32Bits::from_bits));
        let expected = SmsgPetDismissSound::new(sound_id, expected_position);
        let decoded = SmsgPetDismissSound::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetDismissSound::OPCODE, 0x0325, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.sound_id(), sound_id, "{name}");
        assert_eq!(decoded.position(), expected_position, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 16, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetDismissSound::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetDismissSound::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_learned_spell_preserves_raw_u32_body() {
    for (name, text, spell) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-learned-spell-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/pet-learned-spell-raw.hex"),
            0x1234_5678,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-learned-spell-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetLearnedSpell::new(spell);
        let decoded = SmsgPetLearnedSpell::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetLearnedSpell::OPCODE, 0x0499, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.spell(), spell, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 4, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetLearnedSpell::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetLearnedSpell::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_unlearned_spell_preserves_raw_u32_body() {
    for (name, text, spell) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-unlearned-spell-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/pet-unlearned-spell-raw.hex"),
            0xDEAD_BEEF,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-unlearned-spell-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetUnlearnedSpell::new(spell);
        let decoded = SmsgPetUnlearnedSpell::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetUnlearnedSpell::OPCODE, 0x049A, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.spell(), spell, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 4, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetUnlearnedSpell::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetUnlearnedSpell::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_abandon_matches_native_full_guid_literal() {
    for (name, text, raw_guid) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-abandon-zero.hex"),
            0,
        ),
        (
            "guid",
            include_str!("fixtures/spec_049/pet-abandon-guid.hex"),
            0x8877_6655_4433_2211,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-abandon-max.hex"),
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetAbandon::new(Guid::new(raw_guid));
        let decoded = CmsgPetAbandon::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetAbandon::OPCODE, 0x0176, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), raw_guid, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 8, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetAbandon::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetAbandon::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_stop_attack_matches_native_full_guid_literal() {
    for (name, text, raw_guid) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-stop-attack-zero.hex"),
            0,
        ),
        (
            "guid",
            include_str!("fixtures/spec_049/pet-stop-attack-guid.hex"),
            0x8877_6655_4433_2211,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-stop-attack-max.hex"),
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetStopAttack::new(Guid::new(raw_guid));
        let decoded = CmsgPetStopAttack::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetStopAttack::OPCODE, 0x02EA, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), raw_guid, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 8, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetStopAttack::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetStopAttack::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_name_query_matches_exact_twelve_byte_native_and_oracle_layout() {
    for (label, text, pet_number, pet_guid) in [
        (
            "source-literal",
            include_str!("fixtures/spec_049/pet-name-query-full-guid.hex"),
            0xDEAD_BEEF,
            0x00FA_CADE_DEAD_BEEF,
        ),
        (
            "zero",
            include_str!("fixtures/spec_049/pet-name-query-zero.hex"),
            0,
            0,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-name-query-max.hex"),
            u32::MAX,
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetNameQuery::new(pet_number, Guid::new(pet_guid));
        let decoded = CmsgPetNameQuery::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetNameQuery::OPCODE, 0x0052, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.pet_number(), pet_number, "{label}");
        assert_eq!(decoded.pet().value(), pet_guid, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 12, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetNameQuery::decode_body(&bytes[..end]).is_err(),
                "{label}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetNameQuery::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_rename_matches_native_conditional_declined_name_layout() {
    for (name, text, pet, pet_name) in [
        (
            "single",
            include_str!("fixtures/spec_049/pet-rename-single.hex"),
            0x8877_6655_4433_2211,
            b"Pet".as_slice(),
        ),
        (
            "maximum-guid",
            include_str!("fixtures/spec_049/pet-rename-max-guid.hex"),
            u64::MAX,
            b"".as_slice(),
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetRename::new(
            Guid::new(pet),
            WireCString::try_from_bytes(pet_name).unwrap(),
            PetNameDeclinedNames::NotIncluded,
        );
        let decoded = CmsgPetRename::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetRename::OPCODE, 0x0177, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), pet, "{name}");
        assert_eq!(decoded.name().as_bytes(), pet_name, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetRename::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetRename::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    let included = fixture(include_str!("fixtures/spec_049/pet-rename-included.hex"));
    let names = [
        WireCString::try_from_bytes(&[0x80]).unwrap(),
        WireCString::try_from_bytes(&[]).unwrap(),
        WireCString::try_from_bytes(&[0xFE]).unwrap(),
        WireCString::try_from_bytes(&[0xFF]).unwrap(),
        WireCString::try_from_bytes(&[0x42]).unwrap(),
    ];
    let expected_included = CmsgPetRename::new(
        Guid::new(0x0102_0304_0506_0708),
        WireCString::try_from_bytes(&[0xFF, 0x41]).unwrap(),
        PetNameDeclinedNames::Included {
            selector: NonZeroU8::new(2).unwrap(),
            names,
        },
    );
    let decoded_included = CmsgPetRename::decode_body(&included).unwrap();
    assert_eq!(decoded_included, expected_included);
    assert_eq!(decoded_included.encoded_body_len().unwrap(), included.len());
    assert_eq!(decoded_included.encode_body().unwrap(), included);
    for end in 0..included.len() {
        assert!(
            CmsgPetRename::decode_body(&included[..end]).is_err(),
            "included prefix {end}"
        );
    }
    assert!(matches!(
        CmsgPetRename::decode_body(&[included.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_name_query_response_preserves_raw_fields_and_conditional_names() {
    let empty = fixture(include_str!(
        "fixtures/spec_049/pet-name-query-response-empty.hex"
    ));
    let expected_empty = SmsgPetNameQueryResponse::new(
        0xDEAD_BEEF,
        WireCString::try_from_bytes(&[]).unwrap(),
        0,
        PetNameDeclinedNames::NotIncluded,
    );
    let decoded_empty = SmsgPetNameQueryResponse::decode_body(&empty).unwrap();
    assert_eq!(SmsgPetNameQueryResponse::OPCODE, 0x0053);
    assert_eq!(decoded_empty, expected_empty);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), empty.len());
    assert_eq!(decoded_empty.encode_body().unwrap(), empty);
    for end in 0..empty.len() {
        assert!(
            SmsgPetNameQueryResponse::decode_body(&empty[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgPetNameQueryResponse::decode_body(&[empty.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let maximum = fixture(include_str!(
        "fixtures/spec_049/pet-name-query-response-max.hex"
    ));
    let decoded_maximum = SmsgPetNameQueryResponse::decode_body(&maximum).unwrap();
    assert_eq!(decoded_maximum.pet_number(), u32::MAX);
    assert_eq!(decoded_maximum.timestamp(), u32::MAX);
    assert_eq!(decoded_maximum.encode_body().unwrap(), maximum);

    let included = fixture(include_str!(
        "fixtures/spec_049/pet-name-query-response-raw-included.hex"
    ));
    let names = [
        WireCString::try_from_bytes(&[0x80]).unwrap(),
        WireCString::try_from_bytes(&[]).unwrap(),
        WireCString::try_from_bytes(&[0xFE]).unwrap(),
        WireCString::try_from_bytes(&[0xFF]).unwrap(),
        WireCString::try_from_bytes(&[0x42]).unwrap(),
    ];
    let expected_included = SmsgPetNameQueryResponse::new(
        0x1234_5678,
        WireCString::try_from_bytes(&[0xFF, 0x50]).unwrap(),
        0xA1B2_C3D4,
        PetNameDeclinedNames::Included {
            selector: NonZeroU8::new(2).unwrap(),
            names,
        },
    );
    let decoded_included = SmsgPetNameQueryResponse::decode_body(&included).unwrap();
    assert_eq!(decoded_included, expected_included);
    assert_eq!(decoded_included.encoded_body_len().unwrap(), included.len());
    assert_eq!(decoded_included.encode_body().unwrap(), included);
    for end in 0..included.len() {
        assert!(
            SmsgPetNameQueryResponse::decode_body(&included[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgPetNameQueryResponse::decode_body(&[included.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_name_invalid_preserves_raw_reason_strings_and_conditional_tail() {
    let no_names = fixture(include_str!(
        "fixtures/spec_049/pet-name-invalid-not-included.hex"
    ));
    let expected_no_names = SmsgPetNameInvalid::new(
        u32::MAX,
        WireCString::try_from_bytes(&[]).unwrap(),
        PetNameDeclinedNames::NotIncluded,
    );
    let decoded_no_names = SmsgPetNameInvalid::decode_body(&no_names).unwrap();
    assert_eq!(SmsgPetNameInvalid::OPCODE, 0x0178);
    assert_eq!(decoded_no_names, expected_no_names);
    assert_eq!(decoded_no_names.reason(), u32::MAX);
    assert_eq!(decoded_no_names.name().as_bytes(), &[] as &[u8]);
    assert_eq!(decoded_no_names.encoded_body_len().unwrap(), no_names.len());
    assert_eq!(decoded_no_names.encode_body().unwrap(), no_names);
    for end in 0..no_names.len() {
        assert!(
            SmsgPetNameInvalid::decode_body(&no_names[..end]).is_err(),
            "prefix {end}"
        );
    }

    let plain_name = fixture(include_str!(
        "fixtures/spec_049/pet-name-invalid-no-names-name.hex"
    ));
    let decoded_plain_name = SmsgPetNameInvalid::decode_body(&plain_name).unwrap();
    assert_eq!(decoded_plain_name.reason(), 0x1122_3344);
    assert_eq!(decoded_plain_name.name().as_bytes(), b"Pet");
    assert_eq!(decoded_plain_name.encode_body().unwrap(), plain_name);

    let included = fixture(include_str!(
        "fixtures/spec_049/pet-name-invalid-raw-included.hex"
    ));
    let names = [
        WireCString::try_from_bytes(&[0x80]).unwrap(),
        WireCString::try_from_bytes(&[]).unwrap(),
        WireCString::try_from_bytes(&[0xFE]).unwrap(),
        WireCString::try_from_bytes(&[0xFF]).unwrap(),
        WireCString::try_from_bytes(&[0x42]).unwrap(),
    ];
    let expected_included = SmsgPetNameInvalid::new(
        0x1234_5678,
        WireCString::try_from_bytes(&[0xFF, 0x41]).unwrap(),
        PetNameDeclinedNames::Included {
            selector: NonZeroU8::new(2).unwrap(),
            names,
        },
    );
    let decoded_included = SmsgPetNameInvalid::decode_body(&included).unwrap();
    assert_eq!(decoded_included, expected_included);
    assert_eq!(decoded_included.reason(), 0x1234_5678);
    assert_eq!(decoded_included.name().as_bytes(), &[0xFF, 0x41]);
    assert_eq!(decoded_included.encoded_body_len().unwrap(), included.len());
    assert_eq!(decoded_included.encode_body().unwrap(), included);
    for end in 0..included.len() {
        assert!(
            SmsgPetNameInvalid::decode_body(&included[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgPetNameInvalid::decode_body(&[included.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_set_action_preserves_single_and_optional_pair_layouts() {
    for (name, text, pet, slot, data) in [
        (
            "single-zero",
            include_str!("fixtures/spec_049/pet-set-action-single-zero.hex"),
            0,
            0,
            0,
        ),
        (
            "single-raw",
            include_str!("fixtures/spec_049/pet-set-action-single-raw.hex"),
            0x8877_6655_4433_2211,
            7,
            0xC101_2345,
        ),
    ] {
        let bytes = fixture(text);
        let expected =
            CmsgPetSetAction::new(Guid::new(pet), PetActionBarUpdate::new(slot, data), None);
        let decoded = CmsgPetSetAction::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetSetAction::OPCODE, 0x0174, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), pet, "{name}");
        assert_eq!(
            decoded.first(),
            PetActionBarUpdate::new(slot, data),
            "{name}"
        );
        assert_eq!(decoded.second(), None, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 16, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetSetAction::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
    }

    for (name, text, pet, first, second) in [
        (
            "double-raw",
            include_str!("fixtures/spec_049/pet-set-action-double-raw.hex"),
            0x8877_6655_4433_2211,
            PetActionBarUpdate::new(5, 0xC101_2345),
            PetActionBarUpdate::new(0xAABB_CCDD, 0x1122_3344),
        ),
        (
            "double-maximum",
            include_str!("fixtures/spec_049/pet-set-action-double-max.hex"),
            u64::MAX,
            PetActionBarUpdate::new(u32::MAX, u32::MAX),
            PetActionBarUpdate::new(u32::MAX, u32::MAX),
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetSetAction::new(Guid::new(pet), first, Some(second));
        let decoded = CmsgPetSetAction::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.first(), first, "{name}");
        assert_eq!(decoded.second(), Some(second), "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 24, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            if end == 16 {
                let one = CmsgPetSetAction::decode_body(&bytes[..end]).unwrap();
                assert_eq!(one.second(), None, "{name}: valid single-body prefix");
            } else {
                assert!(
                    CmsgPetSetAction::decode_body(&bytes[..end]).is_err(),
                    "{name}: prefix {end}"
                );
            }
        }
        assert!(matches!(
            CmsgPetSetAction::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_action_matches_native_guid_data_target_layout() {
    for (name, text, pet, data, target) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-action-zero.hex"),
            0,
            0,
            0,
        ),
        (
            "packed-target",
            include_str!("fixtures/spec_049/pet-action-packed-target.hex"),
            0x8877_6655_4433_2211,
            0xC101_2345,
            0x1020_3040_5060_7080,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-action-max.hex"),
            u64::MAX,
            u32::MAX,
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetAction::new(Guid::new(pet), data, Guid::new(target));
        let decoded = CmsgPetAction::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetAction::OPCODE, 0x0175, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), pet, "{name}");
        assert_eq!(decoded.data(), data, "{name}");
        assert_eq!(decoded.target().value(), target, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 20, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetAction::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetAction::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_guids_validate_count_and_match_independent_fixtures() {
    for (name, text, raw_guids) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-guids-zero-count.hex"),
            &[][..],
        ),
        (
            "one",
            include_str!("fixtures/spec_049/pet-guids-one.hex"),
            &[0x8877_6655_4433_2211][..],
        ),
        (
            "multiple",
            include_str!("fixtures/spec_049/pet-guids-multiple.hex"),
            &[0x8877_6655_4433_2211, u64::MAX][..],
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetGuids::new(raw_guids.iter().copied().map(Guid::new).collect());
        let decoded = SmsgPetGuids::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetGuids::OPCODE, 0x04AA, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.guids().len(), raw_guids.len(), "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetGuids::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetGuids::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    let impossible_count = fixture(include_str!(
        "fixtures/spec_049/pet-guids-count-max-no-elements.hex"
    ));
    assert!(matches!(
        SmsgPetGuids::decode_body(&impossible_count),
        Err(PetError::Read(
            ReadError::Truncated { .. } | ReadError::LengthOverflow { .. }
        ))
    ));
}

#[test]
fn pet_action_feedback_matches_native_conditional_spell_id_layout() {
    for (name, text, raw, spell_id) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-action-feedback-zero.hex"),
            0,
            None,
        ),
        (
            "known-no-tail",
            include_str!("fixtures/spec_049/pet-action-feedback-known.hex"),
            4,
            None,
        ),
        (
            "unknown-no-tail",
            include_str!("fixtures/spec_049/pet-action-feedback-raw.hex"),
            u8::MAX,
            None,
        ),
        (
            "feedback-two-zero-spell",
            include_str!("fixtures/spec_049/pet-action-feedback-spell-zero.hex"),
            2,
            Some(0),
        ),
        (
            "feedback-three-max-spell",
            include_str!("fixtures/spec_049/pet-action-feedback-spell-max.hex"),
            3,
            Some(u32::MAX),
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetActionFeedback::try_new(raw, spell_id).unwrap();
        let decoded = SmsgPetActionFeedback::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetActionFeedback::OPCODE, 0x02C6, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.feedback(), raw, "{name}");
        assert_eq!(decoded.spell_id(), spell_id, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetActionFeedback::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetActionFeedback::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    assert!(matches!(
        SmsgPetActionFeedback::try_new(2, None),
        Err(PetError::InvalidFeedbackSpellIdPresence {
            feedback: 2,
            required: true,
            present: false
        })
    ));
    assert!(matches!(
        SmsgPetActionFeedback::try_new(4, Some(1)),
        Err(PetError::InvalidFeedbackSpellIdPresence {
            feedback: 4,
            required: false,
            present: true
        })
    ));
}

#[test]
fn pet_mode_preserves_raw_state_octets_and_native_body_length() {
    for (name, text, guid, state) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-mode-zero.hex"),
            0,
            [0, 0, 0, 0],
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/pet-mode-raw.hex"),
            0x8877_6655_4433_2211,
            [0x22, 0x33, 0xFE, 0x80],
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-mode-max.hex"),
            u64::MAX,
            [u8::MAX; 4],
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetMode::new(Guid::new(guid), state[0], state[1], state[2], state[3]);
        let decoded = SmsgPetMode::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetMode::OPCODE, 0x017A, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), guid, "{name}");
        assert_eq!(decoded.react_state(), state[0], "{name}");
        assert_eq!(decoded.command_state(), state[1], "{name}");
        assert_eq!(decoded.unknown(), state[2], "{name}");
        assert_eq!(decoded.pet_enabled(), state[3], "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 12, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetMode::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetMode::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_renameable_matches_native_empty_handler_body() {
    let bytes = include_bytes!("fixtures/spec_049/pet-renameable-empty.hex");
    let expected = SmsgPetRenameable::new();
    let decoded = SmsgPetRenameable::decode_body(bytes).unwrap();

    assert_eq!(SmsgPetRenameable::OPCODE, 0x0475);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert!(matches!(
        SmsgPetRenameable::decode_body(&[0xEE]),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_cancel_aura_matches_native_guid_and_spell_layout() {
    for (name, text, raw_guid, spell) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-cancel-aura-zero.hex"),
            0,
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/pet-cancel-aura-raw.hex"),
            0x8877_6655_4433_2211,
            0x1234_5678,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-cancel-aura-max.hex"),
            u64::MAX,
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetCancelAura::new(Guid::new(raw_guid), spell);
        let decoded = CmsgPetCancelAura::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetCancelAura::OPCODE, 0x026B, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), raw_guid, "{name}");
        assert_eq!(decoded.spell(), spell, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 12, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetCancelAura::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetCancelAura::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_spells_zero_guid_removes_action_bar() {
    let removal = fixture(include_str!("fixtures/spec_049/pet-spells-remove-zero.hex"));
    let removed = SmsgPetSpells::removed();
    let decoded_removal = SmsgPetSpells::decode_body(&removal).unwrap();
    assert_eq!(SmsgPetSpells::OPCODE, 0x0179);
    assert_eq!(decoded_removal, removed);
    assert_eq!(decoded_removal.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded_removal.encode_body().unwrap(), removal);
    for end in 0..removal.len() {
        assert!(
            SmsgPetSpells::decode_body(&removal[..end]).is_err(),
            "removal prefix {end}"
        );
    }
    assert!(matches!(
        SmsgPetSpells::decode_body(&[removal.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn pet_spells_active_layout_matches_native_counted_arrays() {
    let bytes = fixture(include_str!(
        "fixtures/spec_049/pet-spells-active-raw-arrays.hex"
    ));
    let action_bars = PetSpellActionBars::try_new(
        0x1234,
        0xA1B2_C3D4,
        0xFE,
        0x80,
        0xABCD,
        [
            0,
            0x1111_1111,
            0x2222_2222,
            0x3333_3333,
            0x4444_4444,
            0x5555_5555,
            0x6666_6666,
            0x7777_7777,
            0x8888_8888,
            0x9999_9999,
        ],
        vec![0x1234_5678, 0xAABB_CCDD],
        vec![PetSpellCooldown::new(
            0xDEAD_BEEF,
            0x3344,
            0x5566_7788,
            0x99AA_BBCC,
        )],
    )
    .unwrap();
    let expected = SmsgPetSpells::active(Guid::new(0x1122_3344_5566_7788), action_bars).unwrap();
    let decoded = SmsgPetSpells::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.pet(), Guid::new(0x1122_3344_5566_7788));
    let decoded_bars = decoded.action_bars().unwrap();
    assert_eq!(decoded_bars.family(), 0x1234);
    assert_eq!(decoded_bars.duration(), 0xA1B2_C3D4);
    assert_eq!(decoded_bars.react_state(), 0xFE);
    assert_eq!(decoded_bars.command_state(), 0x80);
    assert_eq!(decoded_bars.flags(), 0xABCD);
    assert_eq!(decoded_bars.spells(), &[0x1234_5678, 0xAABB_CCDD]);
    assert_eq!(decoded_bars.cooldowns()[0].spell_id(), 0xDEAD_BEEF);
    assert_eq!(decoded_bars.cooldowns()[0].category(), 0x3344);
    assert_eq!(decoded_bars.cooldowns()[0].cooldown(), 0x5566_7788);
    assert_eq!(decoded_bars.cooldowns()[0].category_cooldown(), 0x99AA_BBCC);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgPetSpells::decode_body(&bytes[..end]).is_err(),
            "active prefix {end}"
        );
    }
    assert!(matches!(
        SmsgPetSpells::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let mut impossible_spell_count = bytes.clone();
    impossible_spell_count[58] = u8::MAX;
    assert!(matches!(
        SmsgPetSpells::decode_body(&impossible_spell_count),
        Err(PetError::Read(ReadError::Truncated { .. }))
    ));
    let mut impossible_cooldown_count = bytes;
    impossible_cooldown_count[67] = u8::MAX;
    assert!(matches!(
        SmsgPetSpells::decode_body(&impossible_cooldown_count),
        Err(PetError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgPetSpells::active(Guid::new(0), decoded_bars.clone()),
        Err(PetError::ZeroPetGuidWithActionBars)
    ));

    let maximum_bars = PetSpellActionBars::try_new(
        0,
        0,
        0,
        0,
        0,
        [0; 10],
        vec![u32::MAX; usize::from(u8::MAX)],
        vec![PetSpellCooldown::default(); usize::from(u8::MAX)],
    )
    .unwrap();
    let maximum = SmsgPetSpells::active(Guid::new(1), maximum_bars).unwrap();
    let maximum_bytes = maximum.encode_body().unwrap();
    assert_eq!(maximum_bytes.len(), 4650);
    assert_eq!(SmsgPetSpells::decode_body(&maximum_bytes).unwrap(), maximum);
    assert!(
        PetSpellActionBars::try_new(0, 0, 0, 0, 0, [0; 10], vec![0; 256], Vec::new(),).is_err()
    );
}

#[test]
fn pet_spell_autocast_preserves_layout_and_checks_boolean_octet() {
    for (name, text, spell, enabled) in [
        (
            "false",
            include_str!("fixtures/spec_049/pet-spell-autocast-false.hex"),
            0,
            false,
        ),
        (
            "true",
            include_str!("fixtures/spec_049/pet-spell-autocast-true.hex"),
            0x1234_5678,
            true,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-spell-autocast-max.hex"),
            u32::MAX,
            true,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetSpellAutocast::new(Guid::new(0x8877_6655_4433_2211), spell, enabled);
        let decoded = CmsgPetSpellAutocast::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetSpellAutocast::OPCODE, 0x02F3, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), 0x8877_6655_4433_2211, "{name}");
        assert_eq!(decoded.spell(), spell, "{name}");
        assert_eq!(decoded.autocast_enabled(), enabled, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 13, "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetSpellAutocast::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetSpellAutocast::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    let invalid = fixture(include_str!(
        "fixtures/spec_049/pet-spell-autocast-invalid-bool.hex"
    ));
    assert!(matches!(
        CmsgPetSpellAutocast::decode_body(&invalid),
        Err(PetError::InvalidBoolean {
            field: "autocast_enabled",
            value: 2
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_pet_message_bodies_do_not_panic(input in collection::vec(any::<u8>(), 0..256)) {
        drop(SmsgPetBroken::decode_body(&input));
        if let Ok(message) = SmsgPetGodMode::decode_body(&input) {
            prop_assert_eq!(input.len(), 1);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        drop(SmsgPetMode::decode_body(&input));
        drop(SmsgPetNameInvalid::decode_body(&input));
        drop(SmsgPetNameQueryResponse::decode_body(&input));
        drop(SmsgPetRenameable::decode_body(&input));
        drop(CmsgPetAbandon::decode_body(&input));
        drop(CmsgPetAction::decode_body(&input));
        drop(CmsgPetRename::decode_body(&input));
        drop(CmsgPetNameQuery::decode_body(&input));
        drop(CmsgPetSetAction::decode_body(&input));
        drop(CmsgPetCancelAura::decode_body(&input));
        drop(CmsgPetSpellAutocast::decode_body(&input));
        drop(CmsgPetStopAttack::decode_body(&input));
        drop(CmsgRequestPetInfo::decode_body(&input));
        drop(SmsgPetGuids::decode_body(&input));
        drop(SmsgPetSpells::decode_body(&input));
        drop(SmsgPetActionFeedback::decode_body(&input));
        drop(SmsgPetActionSound::decode_body(&input));
        drop(SmsgPetDismissSound::decode_body(&input));
        drop(SmsgPetLearnedSpell::decode_body(&input));
        drop(SmsgPetUnlearnedSpell::decode_body(&input));
        prop_assert!(input.len() <= 255);
    }
}
