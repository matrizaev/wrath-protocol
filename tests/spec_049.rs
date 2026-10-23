//! SPEC-049 pet-message body tests.

use std::num::NonZeroU8;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, proptest};
use wrath_protocol::codec::{ReadError, WriteError};
use wrath_protocol::types::{F32Bits, Guid, Vector3, WireCString};
use wrath_protocol::world::messages::pet::{
    CmsgBuyStableSlot, CmsgDismissCritter, CmsgListStabledPets, CmsgPetAbandon, CmsgPetAction,
    CmsgPetCancelAura, CmsgPetLearnTalent, CmsgPetNameQuery, CmsgPetRename, CmsgPetSetAction,
    CmsgPetSpellAutocast, CmsgPetStopAttack, CmsgRequestPetInfo, CmsgStablePet, CmsgStableSwapPet,
    CmsgUnstablePet, PetAction, PetActionBarUpdate, PetError, PetNameDeclinedNames,
    PetSpellActionBars, PetSpellCooldown, SmsgListStabledPets, SmsgPetActionFeedback,
    SmsgPetActionSound, SmsgPetBroken, SmsgPetDismissSound, SmsgPetGodMode, SmsgPetGuids,
    SmsgPetLearnedSpell, SmsgPetMode, SmsgPetNameInvalid, SmsgPetNameQueryResponse,
    SmsgPetRenameable, SmsgPetSpells, SmsgPetTameFailure, SmsgPetUnlearnedSpell,
    SmsgPetUpdateComboPoints, SmsgStableResult, StablePetName, StabledPet,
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

#[expect(
    clippy::expect_used,
    reason = "property-test helper treats failure to encode a validated message as a test failure"
)]
fn assert_arbitrary_decode_is_canonical<T, DecodeError, EncodeError>(
    input: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, DecodeError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, EncodeError>,
) where
    T: std::fmt::Debug + PartialEq,
    DecodeError: std::fmt::Debug,
    EncodeError: std::fmt::Debug,
{
    let Ok(message) = decode(input) else {
        return;
    };

    let encoded = encode(&message).expect("successfully decoded message must encode");
    let decoded_again = decode(&encoded).expect("canonical encoding must decode");
    assert_eq!(
        decoded_again, message,
        "canonical re-encoding must preserve decoded wire meaning"
    );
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
fn pet_stable_opcodes_match_catalog_and_client_width_contract() {
    for opcode in [
        0x0173, 0x026F, 0x0270, 0x0271, 0x0272, 0x0273, 0x0275, 0x047A, 0x048D, 0x0492,
    ] {
        assert_eq!(
            opcode_info(opcode).unwrap().codec_status(),
            CodecStatus::Implemented,
            "opcode {opcode:#06X}"
        );
    }

    let client_opcodes: [u32; 16] = [
        CmsgPetNameQuery::OPCODE,
        CmsgPetSetAction::OPCODE,
        CmsgPetAction::OPCODE,
        CmsgPetAbandon::OPCODE,
        CmsgPetRename::OPCODE,
        CmsgPetCancelAura::OPCODE,
        CmsgListStabledPets::OPCODE,
        CmsgStablePet::OPCODE,
        CmsgUnstablePet::OPCODE,
        CmsgBuyStableSlot::OPCODE,
        CmsgStableSwapPet::OPCODE,
        CmsgRequestPetInfo::OPCODE,
        CmsgPetStopAttack::OPCODE,
        CmsgPetSpellAutocast::OPCODE,
        CmsgPetLearnTalent::OPCODE,
        CmsgDismissCritter::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x0052, 0x0174, 0x0175, 0x0176, 0x0177, 0x026B, 0x026F, 0x0270, 0x0271, 0x0272, 0x0275,
            0x0279, 0x02EA, 0x02F3, 0x047A, 0x048D,
        ],
        "client opcode API uses u32 without changing opcode values"
    );
}

#[test]
fn pet_catalog_only_controls_have_no_body_codec_for_build_12340() {
    for opcode in [0x001C, 0x0274, 0x02F0, 0x02F1, 0x047B] {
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
        let expected = CmsgPetAction::new(Guid::new(pet), PetAction::new(data), Guid::new(target));
        let decoded = CmsgPetAction::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetAction::OPCODE, 0x0175, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.pet().value(), pet, "{name}");
        assert_eq!(decoded.data().raw_bits(), data, "{name}");
        assert_eq!(decoded.data().action_id(), data & 0x00FF_FFFF, "{name}");
        assert_eq!(decoded.data().state_bits(), data >> 24, "{name}");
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

#[test]
fn pet_tame_failure_preserves_native_raw_reason_octet() {
    for (name, text, reason) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-tame-failure-zero.hex"),
            0,
        ),
        (
            "known",
            include_str!("fixtures/spec_049/pet-tame-failure-known.hex"),
            7,
        ),
        (
            "raw maximum",
            include_str!("fixtures/spec_049/pet-tame-failure-raw.hex"),
            u8::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetTameFailure::new(reason);
        let decoded = SmsgPetTameFailure::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetTameFailure::OPCODE, 0x0173, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.reason(), reason, "{name}");
        assert_eq!(expected.encoded_body_len().unwrap(), 1, "{name}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{name}");
        assert!(
            SmsgPetTameFailure::decode_body(&[]).is_err(),
            "{name}: empty prefix"
        );
        assert!(matches!(
            SmsgPetTameFailure::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_learn_talent_matches_full_guid_and_two_raw_words() {
    for (name, text, pet, talent, rank) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-learn-talent-zero.hex"),
            0,
            0,
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/pet-learn-talent-raw.hex"),
            0x8877_6655_4433_2211,
            0x1234_5678,
            0xAABB_CCDD,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-learn-talent-max.hex"),
            u64::MAX,
            u32::MAX,
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgPetLearnTalent::new(Guid::new(pet), talent, rank);
        let decoded = CmsgPetLearnTalent::decode_body(&bytes).unwrap();
        assert_eq!(CmsgPetLearnTalent::OPCODE, 0x047A, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(expected.encoded_body_len().unwrap(), 16, "{name}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgPetLearnTalent::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgPetLearnTalent::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn dismiss_critter_matches_native_full_guid_body() {
    for (name, text, critter) in [
        (
            "zero",
            include_str!("fixtures/spec_049/dismiss-critter-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/dismiss-critter-guid.hex"),
            0x8877_6655_4433_2211,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/dismiss-critter-max.hex"),
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgDismissCritter::new(Guid::new(critter));
        let decoded = CmsgDismissCritter::decode_body(&bytes).unwrap();
        assert_eq!(CmsgDismissCritter::OPCODE, 0x048D, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(expected.encoded_body_len().unwrap(), 8, "{name}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                CmsgDismissCritter::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            CmsgDismissCritter::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn pet_combo_points_uses_two_packed_guids_and_raw_octet() {
    for (name, text, unit, target, points) in [
        (
            "zero",
            include_str!("fixtures/spec_049/pet-combo-points-zero.hex"),
            0,
            0,
            0,
        ),
        (
            "multiple",
            include_str!("fixtures/spec_049/pet-combo-points-multiple.hex"),
            0x8877_6655_4433_2211,
            0xAA,
            5,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_049/pet-combo-points-max.hex"),
            u64::MAX,
            u64::MAX,
            u8::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPetUpdateComboPoints::new(Guid::new(unit), Guid::new(target), points);
        let decoded = SmsgPetUpdateComboPoints::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPetUpdateComboPoints::OPCODE, 0x0492, "{name}");
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.combo_points(), points, "{name}");
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{name}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPetUpdateComboPoints::decode_body(&bytes[..end]).is_err(),
                "{name}: prefix {end}"
            );
        }
        assert!(matches!(
            SmsgPetUpdateComboPoints::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    let noncanonical = [0x01, 0x00, 0x00, 0x00];
    let decoded = SmsgPetUpdateComboPoints::decode_body(&noncanonical).unwrap();
    assert_eq!(decoded.unit(), Guid::new(0));
    assert_eq!(decoded.target(), Guid::new(0));
    assert_eq!(decoded.combo_points(), 0);
    assert_eq!(decoded.encode_body().unwrap(), [0x00, 0x00, 0x00]);
}

#[test]
fn stable_result_messages_match_exact_wire_layouts_and_boundaries() {
    for (name, text, result) in [
        (
            "zero",
            include_str!("fixtures/spec_049/stable-result-zero.hex"),
            0,
        ),
        (
            "known",
            include_str!("fixtures/spec_049/stable-result-known.hex"),
            8,
        ),
        (
            "raw",
            include_str!("fixtures/spec_049/stable-result-raw.hex"),
            u8::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let message = SmsgStableResult::new(result);
        assert_eq!(SmsgStableResult::OPCODE, 0x0273, "{name}");
        assert_eq!(
            SmsgStableResult::decode_body(&bytes).unwrap(),
            message,
            "{name}"
        );
        assert_eq!(message.result(), result, "{name}");
        assert_eq!(message.encoded_body_len().unwrap(), 1, "{name}");
        assert_eq!(message.encode_body().unwrap(), bytes, "{name}");
        assert!(matches!(
            SmsgStableResult::decode_body(&[]),
            Err(PetError::Read(ReadError::Truncated { .. }))
        ));
        assert!(matches!(
            SmsgStableResult::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
            Err(PetError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn stable_request_messages_match_exact_wire_layouts() {
    let full_guid = Guid::new(0x8877_6655_4433_2211);
    let list = fixture(include_str!("fixtures/spec_049/stable-list-client.hex"));
    let list_message = CmsgListStabledPets::new(full_guid);
    assert_eq!(CmsgListStabledPets::OPCODE, 0x026F);
    assert_eq!(
        CmsgListStabledPets::decode_body(&list).unwrap(),
        list_message
    );
    assert_eq!(list_message.encoded_body_len().unwrap(), 8);
    assert_eq!(list_message.encode_body().unwrap(), list);
    for end in 0..list.len() {
        assert!(CmsgListStabledPets::decode_body(&list[..end]).is_err());
    }
    assert!(matches!(
        CmsgListStabledPets::decode_body(&[list.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let stable = fixture(include_str!("fixtures/spec_049/stable-pet-request.hex"));
    let stable_message = CmsgStablePet::new(full_guid);
    assert_eq!(CmsgStablePet::OPCODE, 0x0270);
    assert_eq!(CmsgStablePet::decode_body(&stable).unwrap(), stable_message);
    assert_eq!(stable_message.encoded_body_len().unwrap(), 8);
    assert_eq!(stable_message.encode_body().unwrap(), stable);
    for end in 0..stable.len() {
        assert!(CmsgStablePet::decode_body(&stable[..end]).is_err());
    }
    assert!(matches!(
        CmsgStablePet::decode_body(&[stable.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let unstable = fixture(include_str!("fixtures/spec_049/stable-unstable-pet.hex"));
    let unstable_message = CmsgUnstablePet::new(full_guid, 0xDEAD_BEEF);
    assert_eq!(CmsgUnstablePet::OPCODE, 0x0271);
    assert_eq!(
        CmsgUnstablePet::decode_body(&unstable).unwrap(),
        unstable_message
    );
    assert_eq!(unstable_message.encoded_body_len().unwrap(), 12);
    assert_eq!(unstable_message.encode_body().unwrap(), unstable);

    let buy = fixture(include_str!("fixtures/spec_049/stable-buy-slot.hex"));
    let buy_message = CmsgBuyStableSlot::new(Guid::new(0x0123_4567_89AB_CDEF));
    assert_eq!(CmsgBuyStableSlot::OPCODE, 0x0272);
    assert_eq!(CmsgBuyStableSlot::decode_body(&buy).unwrap(), buy_message);
    assert_eq!(buy_message.encoded_body_len().unwrap(), 8);
    assert_eq!(buy_message.encode_body().unwrap(), buy);
    assert!(matches!(
        CmsgBuyStableSlot::decode_body(&[buy.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let swap = fixture(include_str!("fixtures/spec_049/stable-swap-pet.hex"));
    let swap_message = CmsgStableSwapPet::new(Guid::new(u64::MAX), 0x0102_0304);
    assert_eq!(CmsgStableSwapPet::OPCODE, 0x0275);
    assert_eq!(CmsgStableSwapPet::decode_body(&swap).unwrap(), swap_message);
    assert_eq!(swap_message.encoded_body_len().unwrap(), 12);
    assert_eq!(swap_message.encode_body().unwrap(), swap);
    assert!(matches!(
        CmsgStableSwapPet::decode_body(&[swap.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
    for end in 0..unstable.len() {
        assert!(CmsgUnstablePet::decode_body(&unstable[..end]).is_err());
    }
    for end in 0..buy.len() {
        assert!(CmsgBuyStableSlot::decode_body(&buy[..end]).is_err());
    }
    for end in 0..swap.len() {
        assert!(CmsgStableSwapPet::decode_body(&swap[..end]).is_err());
    }
    assert!(matches!(
        CmsgUnstablePet::decode_body(&[unstable.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn stable_list_server_validates_count_and_preserves_nested_records() {
    let empty = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-empty.hex"
    ));
    let empty_message =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, Vec::new()).unwrap();
    assert_eq!(SmsgListStabledPets::OPCODE, 0x026F);
    assert_eq!(
        SmsgListStabledPets::decode_body(&empty).unwrap(),
        empty_message
    );
    assert_eq!(empty_message.encoded_body_len().unwrap(), 10);
    assert_eq!(empty_message.encode_body().unwrap(), empty);

    let bytes = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-multiple.hex"
    ));
    let decoded = SmsgListStabledPets::decode_body(&bytes).unwrap();
    assert_eq!(decoded.npc(), Guid::new(0x8877_6655_4433_2211));
    assert_eq!(decoded.stable_slots(), 4);
    assert_eq!(decoded.pets().len(), 2);
    assert_eq!(decoded.pets()[0].pet_number, 0x0102_0304);
    assert_eq!(decoded.pets()[0].entry, 0xAABB_CCDD);
    assert_eq!(decoded.pets()[0].level, 80);
    assert_eq!(decoded.pets()[0].name.as_bytes(), b"Mite");
    assert_eq!(decoded.pets()[0].slot, 1);
    assert_eq!(decoded.pets()[1].pet_number, 0x0506_0708);
    assert_eq!(decoded.pets()[1].entry, 0x1122_3344);
    assert_eq!(decoded.pets()[1].level, 70);
    assert_eq!(decoded.pets()[1].name.as_bytes(), b"Wolf");
    assert_eq!(decoded.pets()[1].slot, 2);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgListStabledPets::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgListStabledPets::decode_body(&[bytes.as_slice(), &[0xEE]].concat()),
        Err(PetError::Read(ReadError::TrailingBytes { .. }))
    ));

    let impossible = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-count-max.hex"
    ));
    assert!(matches!(
        SmsgListStabledPets::decode_body(&impossible),
        Err(PetError::Read(ReadError::Truncated { .. }))
    ));

    let maximum_pets: Vec<StabledPet> = (0..u8::MAX)
        .map(|index| StabledPet {
            pet_number: u32::from(index),
            entry: u32::from(index),
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 0xFD,
        })
        .collect();
    let expected_first = StabledPet {
        pet_number: 0,
        entry: 0,
        level: 80,
        name: StablePetName::try_from_bytes(&[]).unwrap(),
        slot: 0xFD,
    };
    let expected_last = StabledPet {
        pet_number: 254,
        entry: 254,
        level: 80,
        name: StablePetName::try_from_bytes(&[]).unwrap(),
        slot: 0xFD,
    };
    let maximum =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, maximum_pets).unwrap();
    let maximum_fixture = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-count-u8-max-active-reuse.hex"
    ));
    assert_eq!(maximum_fixture.len(), 3_580);
    assert_eq!(maximum.encoded_body_len().unwrap(), maximum_fixture.len());
    assert_eq!(maximum.encode_body().unwrap(), maximum_fixture);
    let maximum_decoded = SmsgListStabledPets::decode_body(&maximum_fixture).unwrap();
    assert_eq!(maximum_decoded, maximum);
    assert_eq!(maximum_decoded.pets().len(), usize::from(u8::MAX));
    assert_eq!(maximum_decoded.pets().first(), Some(&expected_first));
    assert_eq!(maximum_decoded.pets().last(), Some(&expected_last));
    for end in 0..maximum_fixture.len() {
        assert!(SmsgListStabledPets::decode_body(&maximum_fixture[..end]).is_err());
    }

    let over_count: Vec<StabledPet> = (0..=u8::MAX)
        .map(|index| StabledPet {
            pet_number: u32::from(index),
            entry: u32::from(index),
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: index,
        })
        .collect();
    assert!(matches!(
        SmsgListStabledPets::try_new(Guid::new(0), 4, over_count),
        Err(PetError::Write(WriteError::LengthOverflow { .. }))
    ));
}

#[test]
fn stable_list_rejects_native_array_overflow_conditionally() {
    let maximum_stabled = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-stabled-max.hex"
    ));
    let expected_pets = vec![
        StabledPet {
            pet_number: 1,
            entry: 0x11,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 2,
            entry: 0x12,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 3,
            entry: 0x13,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 4,
            entry: 0x14,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 5,
            entry: 0x15,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
    ];
    let expected =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, expected_pets).unwrap();
    let decoded = SmsgListStabledPets::decode_body(&maximum_stabled).unwrap();
    assert_eq!(maximum_stabled.len(), 80);
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), maximum_stabled.len());
    assert_eq!(expected.encode_body().unwrap(), maximum_stabled);
    for end in 0..maximum_stabled.len() {
        assert!(SmsgListStabledPets::decode_body(&maximum_stabled[..end]).is_err());
    }

    for (label, input) in [
        (
            "sixth stabled row",
            fixture(include_str!(
                "fixtures/spec_049/stable-list-server-stabled-overflow.hex"
            )),
        ),
        (
            "row after fifth stabled row, even when active",
            fixture(include_str!(
                "fixtures/spec_049/stable-list-server-stabled-max-then-active-overflow.hex"
            )),
        ),
    ] {
        assert_eq!(input.len(), 94, "{label} fixture length");
        assert!(matches!(
            SmsgListStabledPets::decode_body(&input),
            Err(PetError::NativeStableListCapacity {
                record_index: 5,
                stabled_records: 5,
            })
        ));
    }

    let invalid_pets: Vec<StabledPet> = (1_u32..=6)
        .map(|pet_number| StabledPet {
            pet_number,
            entry: pet_number,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: if pet_number == 6 { 1 } else { 2 },
        })
        .collect();
    assert!(matches!(
        SmsgListStabledPets::try_new(Guid::new(0), 4, invalid_pets),
        Err(PetError::NativeStableListCapacity {
            record_index: 5,
            stabled_records: 5,
        })
    ));
}

#[test]
fn stable_list_active_rows_reuse_native_storage_without_advancing_stable_index() {
    let bytes = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-active-reuse.hex"
    ));
    let expected_pets = vec![
        StabledPet {
            pet_number: 1,
            entry: 0x11,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 2,
            entry: 0x12,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 3,
            entry: 0x13,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 4,
            entry: 0x14,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 2,
        },
        StabledPet {
            pet_number: 5,
            entry: 0x15,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 1,
        },
        StabledPet {
            pet_number: 6,
            entry: 0x16,
            level: 80,
            name: StablePetName::try_from_bytes(&[]).unwrap(),
            slot: 1,
        },
    ];
    let expected =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, expected_pets).unwrap();
    let decoded = SmsgListStabledPets::decode_body(&bytes).unwrap();
    assert_eq!(bytes.len(), 94);
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgListStabledPets::decode_body(&bytes[..end]).is_err());
    }
}

#[test]
fn stable_list_accepts_name_filling_native_buffer_before_state_byte() {
    let max_safe_bytes = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-name-79-content.hex"
    ));
    let max_safe_name = [0x41; 79];
    let max_safe_pet = StabledPet {
        pet_number: 0x0102_0304,
        entry: 0x1122_3344,
        level: 80,
        name: StablePetName::try_from_bytes(&max_safe_name).unwrap(),
        slot: 2,
    };
    let max_safe =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, vec![max_safe_pet])
            .unwrap();
    let decoded_max_safe = SmsgListStabledPets::decode_body(&max_safe_bytes).unwrap();
    assert_eq!(max_safe_bytes.len(), 103);
    assert_eq!(decoded_max_safe, max_safe);
    assert_eq!(max_safe.encode_body().unwrap(), max_safe_bytes);

    let bytes = fixture(include_str!(
        "fixtures/spec_049/stable-list-server-name-80-content.hex"
    ));
    let name_bytes = [0x41; 80];
    let expected_pet = StabledPet {
        pet_number: 0x0102_0304,
        entry: 0x1122_3344,
        level: 80,
        name: StablePetName::try_from_bytes(&name_bytes).unwrap(),
        slot: 2,
    };
    let expected =
        SmsgListStabledPets::try_new(Guid::new(0x8877_6655_4433_2211), 4, vec![expected_pet])
            .unwrap();
    let decoded = SmsgListStabledPets::decode_body(&bytes).unwrap();

    assert_eq!(bytes.len(), 104);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.pets()[0].name.as_bytes(), name_bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgListStabledPets::decode_body(&bytes[..end]).is_err(),
            "full-native-buffer name prefix {end}"
        );
    }
}

fn assert_arbitrary_fixed_pet_decoders_are_canonical(input: &[u8]) {
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetBroken::decode_body,
        SmsgPetBroken::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetGodMode::decode_body,
        SmsgPetGodMode::encode_body,
    );
    assert_arbitrary_decode_is_canonical(input, SmsgPetMode::decode_body, SmsgPetMode::encode_body);
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetRenameable::decode_body,
        SmsgPetRenameable::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetTameFailure::decode_body,
        SmsgPetTameFailure::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgStableResult::decode_body,
        SmsgStableResult::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetLearnedSpell::decode_body,
        SmsgPetLearnedSpell::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetUnlearnedSpell::decode_body,
        SmsgPetUnlearnedSpell::encode_body,
    );
}

fn assert_arbitrary_pet_request_decoders_are_canonical(input: &[u8]) {
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetNameInvalid::decode_body,
        SmsgPetNameInvalid::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetNameQueryResponse::decode_body,
        SmsgPetNameQueryResponse::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetAbandon::decode_body,
        CmsgPetAbandon::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetAction::decode_body,
        CmsgPetAction::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetRename::decode_body,
        CmsgPetRename::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetNameQuery::decode_body,
        CmsgPetNameQuery::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetSetAction::decode_body,
        CmsgPetSetAction::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetCancelAura::decode_body,
        CmsgPetCancelAura::encode_body,
    );
}

fn assert_arbitrary_pet_spell_decoders_are_canonical(input: &[u8]) {
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetSpellAutocast::decode_body,
        CmsgPetSpellAutocast::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetStopAttack::decode_body,
        CmsgPetStopAttack::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgDismissCritter::decode_body,
        CmsgDismissCritter::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgPetLearnTalent::decode_body,
        CmsgPetLearnTalent::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgRequestPetInfo::decode_body,
        CmsgRequestPetInfo::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetGuids::decode_body,
        SmsgPetGuids::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetSpells::decode_body,
        SmsgPetSpells::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetActionFeedback::decode_body,
        SmsgPetActionFeedback::encode_body,
    );
}

fn assert_arbitrary_pet_stable_decoders_are_canonical(input: &[u8]) {
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetActionSound::decode_body,
        SmsgPetActionSound::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetDismissSound::decode_body,
        SmsgPetDismissSound::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgPetUpdateComboPoints::decode_body,
        SmsgPetUpdateComboPoints::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgListStabledPets::decode_body,
        CmsgListStabledPets::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgStablePet::decode_body,
        CmsgStablePet::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgUnstablePet::decode_body,
        CmsgUnstablePet::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgBuyStableSlot::decode_body,
        CmsgBuyStableSlot::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        CmsgStableSwapPet::decode_body,
        CmsgStableSwapPet::encode_body,
    );
    assert_arbitrary_decode_is_canonical(
        input,
        SmsgListStabledPets::decode_body,
        SmsgListStabledPets::encode_body,
    );
}

fn assert_all_pet_decoders_are_canonical(input: &[u8]) {
    // Packed GUID input may be noncanonical, so compare decoded meaning rather
    // than requiring re-encoded bytes to equal input.
    assert_arbitrary_fixed_pet_decoders_are_canonical(input);
    assert_arbitrary_pet_request_decoders_are_canonical(input);
    assert_arbitrary_pet_spell_decoders_are_canonical(input);
    assert_arbitrary_pet_stable_decoders_are_canonical(input);
}

proptest! {
    #[test]
    fn arbitrary_pet_message_bodies_do_not_panic(input in collection::vec(any::<u8>(), 0..256)) {
        assert_all_pet_decoders_are_canonical(&input);
        prop_assert!(input.len() <= 255);
    }
}
