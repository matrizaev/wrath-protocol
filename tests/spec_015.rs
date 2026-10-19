//! Public exact-byte, boundary, and arbitrary-input tests for SPEC-015.

use proptest::prelude::*;
use wrath_protocol::types::{F32Bits, Guid, Vector3, Vector4, WireCString};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::character::{
    CHARACTER_EQUIPMENT_SLOTS, CharCreateFields, CharacterAppearanceRequestFields,
    CharacterCustomizeData, CharacterCustomizeDataFields, CharacterEquipment, CharacterError,
    CharacterFactionChangeData, CharacterFactionChangeDataFields, CharacterFactionChangeFields,
    CharacterRecord, CharacterRecordFields, CharacterRenameData, CharacterServiceResult,
    CmsgAlterAppearance, CmsgCharCreate, CmsgCharCustomize, CmsgCharDelete, CmsgCharEnum,
    CmsgCharFactionChange, CmsgCharRaceChange, CmsgCharRename, CmsgPlayerLogin, CmsgRealmSplit,
    SmsgBarberShopResult, SmsgCharCreate, SmsgCharCustomize, SmsgCharDelete, SmsgCharEnum,
    SmsgCharFactionChange, SmsgCharRename, SmsgCharacterLoginFailed, SmsgEnableBarberShop,
    SmsgInvalidPromotionCode, SmsgLoginVerifyWorld, SmsgRealmSplit,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, OpcodeError, ServerOpcode, resolve_client_opcode,
    resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in synthetic fixtures contain explicitly valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "test values use explicitly NUL-free strings"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "prefix lengths are derived from the fixture currently tested"
)]
fn assert_every_strict_prefix_fails<T>(
    bytes: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, CharacterError>,
) {
    for length in 0..bytes.len() {
        assert!(
            decode(bytes.get(..length).unwrap()).is_err(),
            "prefix length {length}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(decode(&trailing).is_err(), "trailing byte accepted");
}

macro_rules! assert_exact_body {
    ($message:expr, $expected:expr) => {{
        let message = $message;
        let expected = &$expected;
        let encoded = message.encode_body().unwrap();
        assert_eq!(encoded.len(), expected.len());
        assert_eq!(encoded.as_slice(), expected.as_slice());
    }};
}

macro_rules! assert_exact_sized_body {
    ($message:expr, $expected:expr) => {{
        let message = $message;
        let expected = &$expected;
        let encoded_len = message.encoded_body_len().unwrap();
        let encoded = message.encode_body().unwrap();
        assert_eq!(encoded_len, expected.len());
        assert_eq!(encoded.as_slice(), expected.as_slice());
    }};
}

#[test]
fn client_character_requests_match_independent_bytes_and_reject_prefixes() {
    let create_bytes = fixture(include_str!("fixtures/spec_015/cmsg-char-create.hex"));
    let create = CmsgCharCreate::decode_body(&create_bytes).unwrap();
    assert_eq!(create.fields().name.as_bytes(), b"X");
    assert_eq!(create.fields().race, 0xFE);
    assert_eq!(create.fields().class, 0xFD);
    assert_eq!(create.fields().gender, 0xFC);
    assert_eq!(create.fields().skin_color, 0xFB);
    assert_eq!(create.fields().face, 0xFA);
    assert_eq!(create.fields().hair_style, 0xF9);
    assert_eq!(create.fields().hair_color, 0xF8);
    assert_eq!(create.fields().facial_hair, 0xF7);
    assert_eq!(create.fields().outfit_id, 0);
    assert_eq!(create.encoded_body_len().unwrap(), 11);
    assert_eq!(create.encode_body().unwrap(), create_bytes);
    let built = CmsgCharCreate::new(CharCreateFields {
        name: wire_string(b"X"),
        race: 0xFE,
        class: 0xFD,
        gender: 0xFC,
        skin_color: 0xFB,
        face: 0xFA,
        hair_style: 0xF9,
        hair_color: 0xF8,
        facial_hair: 0xF7,
        outfit_id: 0,
    });
    assert_exact_sized_body!(built, create_bytes);
    assert_every_strict_prefix_fails(&create_bytes, CmsgCharCreate::decode_body);
    let empty_request = fixture(include_str!("fixtures/spec_015/cmsg-char-enum-empty.hex"));
    assert_eq!(
        CmsgCharEnum::decode_body(&empty_request).unwrap(),
        CmsgCharEnum::new()
    );
    assert_eq!(CmsgCharEnum::new().encoded_body_len(), 0);
    assert_exact_body!(CmsgCharEnum::new(), empty_request);
    assert!(CmsgCharEnum::decode_body(&[0]).is_err());

    let delete_bytes = fixture(include_str!("fixtures/spec_015/cmsg-char-delete.hex"));
    let deleted = CmsgCharDelete::decode_body(&delete_bytes).unwrap();
    assert_eq!(deleted.character.value(), 0xF123_4567_89AB_CDEF);
    assert_eq!(deleted.encoded_body_len(), 8);
    assert_exact_body!(
        CmsgCharDelete {
            character: Guid::new(0xF123_4567_89AB_CDEF),
        },
        delete_bytes
    );
    assert_every_strict_prefix_fails(&delete_bytes, CmsgCharDelete::decode_body);

    let login_bytes = fixture(include_str!("fixtures/spec_015/cmsg-player-login.hex"));
    let login = CmsgPlayerLogin::decode_body(&login_bytes).unwrap();
    assert_eq!(login.character.value(), 0xF123_4567_89AB_CDEF);
    assert_eq!(login.encoded_body_len(), 8);
    assert_exact_body!(
        CmsgPlayerLogin {
            character: Guid::new(0xF123_4567_89AB_CDEF),
        },
        login_bytes
    );
    assert_every_strict_prefix_fails(&login_bytes, CmsgPlayerLogin::decode_body);

    let rename_bytes = fixture(include_str!("fixtures/spec_015/cmsg-char-rename.hex"));
    let rename = CmsgCharRename::decode_body(&rename_bytes).unwrap();
    assert_eq!(rename.character.value(), 0xF123_4567_89AB_CDEF);
    assert_eq!(rename.new_name.as_bytes(), b"Nm");
    assert_exact_sized_body!(
        CmsgCharRename {
            character: Guid::new(0xF123_4567_89AB_CDEF),
            new_name: wire_string(b"Nm"),
        },
        rename_bytes
    );
    assert_every_strict_prefix_fails(&rename_bytes, CmsgCharRename::decode_body);
}

const EQUIPMENT_ONE: [CharacterEquipment; CHARACTER_EQUIPMENT_SLOTS] = [
    CharacterEquipment::new(0x1000_0000, 0x80, 0x2000_0000),
    CharacterEquipment::new(0x1000_0001, 0x81, 0x2000_0001),
    CharacterEquipment::new(0x1000_0002, 0x82, 0x2000_0002),
    CharacterEquipment::new(0x1000_0003, 0x83, 0x2000_0003),
    CharacterEquipment::new(0x1000_0004, 0x84, 0x2000_0004),
    CharacterEquipment::new(0x1000_0005, 0x85, 0x2000_0005),
    CharacterEquipment::new(0x1000_0006, 0x86, 0x2000_0006),
    CharacterEquipment::new(0x1000_0007, 0x87, 0x2000_0007),
    CharacterEquipment::new(0x1000_0008, 0x88, 0x2000_0008),
    CharacterEquipment::new(0x1000_0009, 0x89, 0x2000_0009),
    CharacterEquipment::new(0x1000_000A, 0x8A, 0x2000_000A),
    CharacterEquipment::new(0x1000_000B, 0x8B, 0x2000_000B),
    CharacterEquipment::new(0x1000_000C, 0x8C, 0x2000_000C),
    CharacterEquipment::new(0x1000_000D, 0x8D, 0x2000_000D),
    CharacterEquipment::new(0x1000_000E, 0x8E, 0x2000_000E),
    CharacterEquipment::new(0x1000_000F, 0x8F, 0x2000_000F),
    CharacterEquipment::new(0x1000_0010, 0x90, 0x2000_0010),
    CharacterEquipment::new(0x1000_0011, 0x91, 0x2000_0011),
    CharacterEquipment::new(0x1000_0012, 0x92, 0x2000_0012),
    CharacterEquipment::new(0x1000_0013, 0x93, 0x2000_0013),
    CharacterEquipment::new(0x1000_0014, 0x94, 0x2000_0014),
    CharacterEquipment::new(0x1000_0015, 0x95, 0x2000_0015),
    CharacterEquipment::new(0x1000_0016, 0x96, 0x2000_0016),
];

const EQUIPMENT_TWO: [CharacterEquipment; CHARACTER_EQUIPMENT_SLOTS] = [
    CharacterEquipment::new(0x3000_0000, 0x40, 0x4000_0000),
    CharacterEquipment::new(0x3000_0001, 0x41, 0x4000_0001),
    CharacterEquipment::new(0x3000_0002, 0x42, 0x4000_0002),
    CharacterEquipment::new(0x3000_0003, 0x43, 0x4000_0003),
    CharacterEquipment::new(0x3000_0004, 0x44, 0x4000_0004),
    CharacterEquipment::new(0x3000_0005, 0x45, 0x4000_0005),
    CharacterEquipment::new(0x3000_0006, 0x46, 0x4000_0006),
    CharacterEquipment::new(0x3000_0007, 0x47, 0x4000_0007),
    CharacterEquipment::new(0x3000_0008, 0x48, 0x4000_0008),
    CharacterEquipment::new(0x3000_0009, 0x49, 0x4000_0009),
    CharacterEquipment::new(0x3000_000A, 0x4A, 0x4000_000A),
    CharacterEquipment::new(0x3000_000B, 0x4B, 0x4000_000B),
    CharacterEquipment::new(0x3000_000C, 0x4C, 0x4000_000C),
    CharacterEquipment::new(0x3000_000D, 0x4D, 0x4000_000D),
    CharacterEquipment::new(0x3000_000E, 0x4E, 0x4000_000E),
    CharacterEquipment::new(0x3000_000F, 0x4F, 0x4000_000F),
    CharacterEquipment::new(0x3000_0010, 0x50, 0x4000_0010),
    CharacterEquipment::new(0x3000_0011, 0x51, 0x4000_0011),
    CharacterEquipment::new(0x3000_0012, 0x52, 0x4000_0012),
    CharacterEquipment::new(0x3000_0013, 0x53, 0x4000_0013),
    CharacterEquipment::new(0x3000_0014, 0x54, 0x4000_0014),
    CharacterEquipment::new(0x3000_0015, 0x55, 0x4000_0015),
    CharacterEquipment::new(0x3000_0016, 0x56, 0x4000_0016),
];

#[expect(
    clippy::unwrap_used,
    reason = "NUL-free names are fixed test constants"
)]
fn character_records() -> Vec<CharacterRecord> {
    vec![
        CharacterRecord::new(CharacterRecordFields {
            guid: Guid::new(0x8877_6655_4433_2211),
            name: WireCString::try_from_bytes(b"A").unwrap(),
            race: 0xFE,
            class: 0xFD,
            gender: 0xFC,
            skin: 0xFB,
            face: 0xFA,
            hair_style: 0xF9,
            hair_color: 0xF8,
            facial_hair: 0xF7,
            level: 0xF6,
            area: 0x1122_3344,
            map: 0x5566_7788,
            position: Vector3::new([
                F32Bits::from_bits(0x3F80_0000),
                F32Bits::from_bits(0xC020_0000),
                F32Bits::from_bits(0x7FC1_2345),
            ]),
            guild_id: 0xAABB_CCDD,
            flags: 0x8000_0005,
            recustomization_flags: 0x4000_000A,
            first_login: 0xFE,
            pet_display_id: 0x0102_0304,
            pet_level: 0xA1B2_C3D4,
            pet_family: 0xF1E2_D3C4,
            equipment: EQUIPMENT_ONE,
        }),
        CharacterRecord::new(CharacterRecordFields {
            guid: Guid::new(0x0123_4567_89AB_CDEF),
            name: WireCString::try_from_bytes(b"Zed").unwrap(),
            race: 1,
            class: 2,
            gender: 3,
            skin: 4,
            face: 5,
            hair_style: 6,
            hair_color: 7,
            facial_hair: 8,
            level: 9,
            area: 0xAABB_CCDD,
            map: 0x1020_3040,
            position: Vector3::new([
                F32Bits::from_bits(0x3F80_0001),
                F32Bits::from_bits(0xBF00_0002),
                F32Bits::from_bits(0x8000_0000),
            ]),
            guild_id: 0x0102_0304,
            flags: 0x0000_0003,
            recustomization_flags: 0x8000_0008,
            first_login: 1,
            pet_display_id: 0x1122_3344,
            pet_level: 0x5566_7788,
            pet_family: 0x99AA_BBCC,
            equipment: EQUIPMENT_TWO,
        }),
    ]
}

#[test]
fn character_enumeration_empty_and_two_record_fixtures_are_exact() {
    let empty = fixture(include_str!("fixtures/spec_015/smsg-char-enum-empty.hex"));
    let empty_message = SmsgCharEnum::decode_body(&empty).unwrap();
    assert_eq!(empty_message.characters(), &[]);
    assert_exact_sized_body!(SmsgCharEnum::try_new(Vec::new()).unwrap(), empty);
    assert_every_strict_prefix_fails(&empty, SmsgCharEnum::decode_body);
    assert!(SmsgCharEnum::decode_body(&[0, 0xEE]).is_err());

    let bytes = fixture(include_str!("fixtures/spec_015/smsg-char-enum-two.hex"));
    let decoded = SmsgCharEnum::decode_body(&bytes).unwrap();
    assert_eq!(decoded.characters(), character_records());
    assert_eq!(decoded.characters().len(), 2);
    assert_eq!(
        decoded.characters()[0].guid().value(),
        0x8877_6655_4433_2211
    );
    assert_eq!(decoded.characters()[0].name().as_bytes(), b"A");
    assert_eq!(decoded.characters()[0].flags(), 0x8000_0005);
    assert_eq!(decoded.characters()[0].recustomization_flags(), 0x4000_000A);
    assert_eq!(decoded.characters()[0].equipment(), &EQUIPMENT_ONE);
    assert_eq!(
        decoded.characters()[1].guid().value(),
        0x0123_4567_89AB_CDEF
    );
    assert_eq!(decoded.characters()[1].name().as_bytes(), b"Zed");
    assert_eq!(decoded.characters()[1].equipment(), &EQUIPMENT_TWO);
    assert_eq!(decoded.encoded_body_len().unwrap(), 545);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    let separately_constructed = SmsgCharEnum::try_new(character_records()).unwrap();
    assert_exact_sized_body!(separately_constructed, bytes);
    assert_every_strict_prefix_fails(&bytes, SmsgCharEnum::decode_body);
    let mut impossible = vec![u8::MAX];
    impossible.extend_from_slice(&[0; 269]);
    assert!(matches!(
        SmsgCharEnum::decode_body(&impossible),
        Err(CharacterError::CharacterCountInfeasible { .. })
    ));
    assert!(matches!(
        SmsgCharEnum::try_new(vec![character_records().remove(0); 256]),
        Err(CharacterError::CountOverflow { .. })
    ));
    let maximum =
        SmsgCharEnum::try_new(vec![character_records().remove(0); usize::from(u8::MAX)]).unwrap();
    let maximum_bytes = maximum.encode_body().unwrap();
    assert_eq!(maximum_bytes.first(), Some(&u8::MAX));
    assert_eq!(maximum.encoded_body_len().unwrap(), 1 + 255 * 271);
    let maximum_frame =
        PreparedServerFrame::new(ServerOpcode::new(SmsgCharEnum::OPCODE), &maximum_bytes).unwrap();
    assert_eq!(maximum_frame.header_len(), 5);
    assert_eq!(maximum_frame.wire_len(), 6 + 255 * 271);
    assert_eq!(
        SmsgCharEnum::decode_body(&maximum_bytes)
            .unwrap()
            .characters()
            .len(),
        usize::from(u8::MAX)
    );
}

#[test]
fn server_simple_results_empty_messages_and_verify_world_match_literals() {
    let create = fixture(include_str!("fixtures/spec_015/smsg-char-create.hex"));
    assert_eq!(SmsgCharCreate::decode_body(&create).unwrap().result, 0x81);
    assert_eq!(SmsgCharCreate { result: 0x81 }.encoded_body_len(), 1);
    assert_exact_body!(SmsgCharCreate { result: 0x81 }, create);
    assert_every_strict_prefix_fails(&create, SmsgCharCreate::decode_body);
    let delete = fixture(include_str!("fixtures/spec_015/smsg-char-delete.hex"));
    assert_eq!(SmsgCharDelete::decode_body(&delete).unwrap().result, 0xFE);
    assert_eq!(SmsgCharDelete { result: 0xFE }.encoded_body_len(), 1);
    assert_exact_body!(SmsgCharDelete { result: 0xFE }, delete);
    assert_every_strict_prefix_fails(&delete, SmsgCharDelete::decode_body);
    let login_fail = fixture(include_str!(
        "fixtures/spec_015/smsg-character-login-failed.hex"
    ));
    assert_eq!(
        SmsgCharacterLoginFailed::decode_body(&login_fail)
            .unwrap()
            .result,
        0x7F
    );
    assert_eq!(
        SmsgCharacterLoginFailed { result: 0x7F }.encoded_body_len(),
        1
    );
    assert_exact_body!(SmsgCharacterLoginFailed { result: 0x7F }, login_fail);
    assert_every_strict_prefix_fails(&login_fail, SmsgCharacterLoginFailed::decode_body);

    let empty = fixture(include_str!(
        "fixtures/spec_015/smsg-invalid-promotion-code.hex"
    ));
    assert_eq!(
        SmsgInvalidPromotionCode::decode_body(&empty).unwrap(),
        SmsgInvalidPromotionCode::new()
    );
    assert_eq!(SmsgInvalidPromotionCode::new().encoded_body_len(), 0);
    assert_exact_body!(SmsgInvalidPromotionCode::new(), empty);
    assert!(SmsgInvalidPromotionCode::decode_body(&[0]).is_err());
    let barber_empty = fixture(include_str!(
        "fixtures/spec_015/smsg-enable-barber-shop.hex"
    ));
    assert_eq!(
        SmsgEnableBarberShop::decode_body(&barber_empty).unwrap(),
        SmsgEnableBarberShop::new()
    );
    assert_eq!(SmsgEnableBarberShop::new().encoded_body_len(), 0);
    assert_exact_body!(SmsgEnableBarberShop::new(), barber_empty);
    assert!(SmsgEnableBarberShop::decode_body(&[0]).is_err());

    let barber = fixture(include_str!(
        "fixtures/spec_015/smsg-barber-shop-result.hex"
    ));
    assert_eq!(
        SmsgBarberShopResult::decode_body(&barber).unwrap().result,
        0x1234_5678
    );
    assert_eq!(
        SmsgBarberShopResult {
            result: 0x1234_5678
        }
        .encoded_body_len(),
        4
    );
    assert_exact_body!(
        SmsgBarberShopResult {
            result: 0x1234_5678
        },
        barber
    );
    assert_every_strict_prefix_fails(&barber, SmsgBarberShopResult::decode_body);

    let verify = fixture(include_str!(
        "fixtures/spec_015/smsg-login-verify-world.hex"
    ));
    let world = SmsgLoginVerifyWorld::decode_body(&verify).unwrap();
    assert_eq!(world.map, 0x1122_3344);
    assert_eq!(
        world.position.components().map(F32Bits::bits),
        [0x3F80_0001, 0xBF00_0002, 0x7FC1_2345, 0x8000_0000]
    );
    assert_eq!(world.encoded_body_len(), 20);
    assert_exact_body!(
        SmsgLoginVerifyWorld {
            map: 0x1122_3344,
            position: Vector4::new([
                F32Bits::from_bits(0x3F80_0001),
                F32Bits::from_bits(0xBF00_0002),
                F32Bits::from_bits(0x7FC1_2345),
                F32Bits::from_bits(0x8000_0000),
            ]),
        },
        verify
    );
    assert_every_strict_prefix_fails(&verify, SmsgLoginVerifyWorld::decode_body);
}

#[test]
fn rename_service_result_shapes_preserve_raw_values_and_require_selected_data() {
    let failure = fixture(include_str!(
        "fixtures/spec_015/smsg-char-rename-failure.hex"
    ));
    let decoded_failure = SmsgCharRename::decode_body(&failure).unwrap();
    assert_eq!(decoded_failure.result().value(), 2);
    assert!(decoded_failure.success().is_none());
    assert_eq!(decoded_failure.encode_body().unwrap(), failure);
    assert_exact_sized_body!(
        SmsgCharRename::try_new(CharacterServiceResult::new(2), None).unwrap(),
        failure
    );
    assert_every_strict_prefix_fails(&failure, SmsgCharRename::decode_body);
    let success = fixture(include_str!(
        "fixtures/spec_015/smsg-char-rename-success.hex"
    ));
    let decoded_success = SmsgCharRename::decode_body(&success).unwrap();
    assert!(decoded_success.result().is_success());
    assert_eq!(
        decoded_success.success().unwrap().character().value(),
        0xF123_4567_89AB_CDEF
    );
    assert_eq!(
        decoded_success.success().unwrap().new_name().as_bytes(),
        b"RR"
    );
    assert_eq!(decoded_success.encode_body().unwrap(), success);
    assert_exact_sized_body!(
        SmsgCharRename::try_new(
            CharacterServiceResult::new(0),
            Some(CharacterRenameData::new(
                Guid::new(0xF123_4567_89AB_CDEF),
                wire_string(b"RR")
            ))
        )
        .unwrap(),
        success
    );
    assert!(matches!(
        SmsgCharRename::try_new(CharacterServiceResult::new(0), None),
        Err(CharacterError::ServiceTailMismatch {
            result: 0,
            has_data: false
        })
    ));
    assert!(
        SmsgCharRename::try_new(
            CharacterServiceResult::new(9),
            Some(CharacterRenameData::new(Guid::new(0), wire_string(b"")))
        )
        .is_err()
    );
    let empty_name = fixture(include_str!(
        "fixtures/spec_015/smsg-char-rename-success-empty.hex"
    ));
    let empty_success = SmsgCharRename::decode_body(&empty_name).unwrap();
    assert_eq!(empty_success.success().unwrap().character(), Guid::new(0));
    assert_eq!(empty_success.success().unwrap().new_name().as_bytes(), b"");
    assert_eq!(empty_success.encode_body().unwrap(), empty_name);
    assert_exact_sized_body!(
        SmsgCharRename::try_new(
            CharacterServiceResult::new(0),
            Some(CharacterRenameData::new(Guid::new(0), wire_string(b"")))
        )
        .unwrap(),
        empty_name
    );
    assert_every_strict_prefix_fails(&success, SmsgCharRename::decode_body);
    assert_every_strict_prefix_fails(&empty_name, SmsgCharRename::decode_body);
}

#[test]
fn realm_split_and_barber_appearance_requests_match_literals() {
    let realm = fixture(include_str!("fixtures/spec_015/smsg-realm-split.hex"));
    let split = SmsgRealmSplit::decode_body(&realm).unwrap();
    assert_eq!(split.realm_id, 0x1122_3344);
    assert_eq!(split.state, 0x5566_7788);
    assert_eq!(split.split_date.as_bytes(), b"ok");
    assert_exact_sized_body!(
        SmsgRealmSplit {
            realm_id: 0x1122_3344,
            state: 0x5566_7788,
            split_date: wire_string(b"ok"),
        },
        realm
    );
    assert_every_strict_prefix_fails(&realm, SmsgRealmSplit::decode_body);
    let request = fixture(include_str!("fixtures/spec_015/cmsg-realm-split.hex"));
    assert_eq!(
        CmsgRealmSplit::decode_body(&request).unwrap().realm_id,
        0x1122_3344
    );
    assert_eq!(
        CmsgRealmSplit {
            realm_id: 0x1122_3344
        }
        .encoded_body_len(),
        4
    );
    assert_exact_body!(
        CmsgRealmSplit {
            realm_id: 0x1122_3344
        },
        request
    );
    assert_every_strict_prefix_fails(&request, CmsgRealmSplit::decode_body);
    let appearance = fixture(include_str!("fixtures/spec_015/cmsg-alter-appearance.hex"));
    let altered = CmsgAlterAppearance::decode_body(&appearance).unwrap();
    assert_eq!(
        [altered.hair, altered.hair_color, altered.facial_hair],
        [0x1122_3344, 0x5566_7788, 0x090A_0B0C]
    );
    assert_eq!(
        CmsgAlterAppearance {
            hair: 0x1122_3344,
            hair_color: 0x5566_7788,
            facial_hair: 0x090A_0B0C,
        }
        .encoded_body_len(),
        12
    );
    assert_exact_body!(
        CmsgAlterAppearance {
            hair: 0x1122_3344,
            hair_color: 0x5566_7788,
            facial_hair: 0x090A_0B0C,
        },
        appearance
    );
    assert_every_strict_prefix_fails(&appearance, CmsgAlterAppearance::decode_body);
}

#[test]
fn customization_codecs_match_exact_literals() {
    let customize_request = fixture(include_str!("fixtures/spec_015/cmsg-char-customize.hex"));
    let customize = CmsgCharCustomize::decode_body(&customize_request).unwrap();
    assert_eq!(customize.fields().character.value(), 0xF123_4567_89AB_CDEF);
    assert_eq!(customize.fields().name.as_bytes(), b"Nm");
    assert_eq!(
        [
            customize.fields().gender,
            customize.fields().skin_color,
            customize.fields().hair_color,
            customize.fields().hair_style,
            customize.fields().facial_hair,
            customize.fields().face
        ],
        [0xFE, 0xFD, 0xFC, 0xFB, 0xFA, 0xF9]
    );
    assert_exact_sized_body!(
        CmsgCharCustomize::new(CharacterAppearanceRequestFields {
            character: Guid::new(0xF123_4567_89AB_CDEF),
            name: wire_string(b"Nm"),
            gender: 0xFE,
            skin_color: 0xFD,
            face: 0xF9,
            hair_style: 0xFB,
            hair_color: 0xFC,
            facial_hair: 0xFA,
        }),
        customize_request
    );
    assert_every_strict_prefix_fails(&customize_request, CmsgCharCustomize::decode_body);

    let customize_failure = fixture(include_str!(
        "fixtures/spec_015/smsg-char-customize-failure.hex"
    ));
    let decoded_failure = SmsgCharCustomize::decode_body(&customize_failure).unwrap();
    assert_eq!(decoded_failure.result().value(), 3);
    assert!(decoded_failure.success().is_none());
    assert_eq!(decoded_failure.encode_body().unwrap(), customize_failure);
    assert_exact_sized_body!(
        SmsgCharCustomize::try_new(CharacterServiceResult::new(3), None).unwrap(),
        customize_failure
    );
    let customize_success = fixture(include_str!(
        "fixtures/spec_015/smsg-char-customize-success.hex"
    ));
    let decoded_success = SmsgCharCustomize::decode_body(&customize_success).unwrap();
    assert_eq!(
        decoded_success.success().unwrap().character().value(),
        0xF123_4567_89AB_CDEF
    );
    assert_eq!(decoded_success.success().unwrap().name().as_bytes(), b"CC");
    assert_eq!(decoded_success.success().unwrap().fields().gender, 0xFE);
    assert_eq!(decoded_success.success().unwrap().fields().skin_color, 0xFD);
    assert_eq!(decoded_success.success().unwrap().fields().face, 0xFC);
    assert_eq!(decoded_success.success().unwrap().fields().hair_style, 0xFB);
    assert_eq!(decoded_success.success().unwrap().fields().hair_color, 0xFA);
    assert_eq!(
        decoded_success.success().unwrap().fields().facial_hair,
        0xF9
    );
    assert_eq!(decoded_success.encode_body().unwrap(), customize_success);
    assert_exact_sized_body!(
        SmsgCharCustomize::try_new(
            CharacterServiceResult::new(0),
            Some(CharacterCustomizeData::new(CharacterCustomizeDataFields {
                character: Guid::new(0xF123_4567_89AB_CDEF),
                name: wire_string(b"CC"),
                gender: 0xFE,
                skin_color: 0xFD,
                face: 0xFC,
                hair_style: 0xFB,
                hair_color: 0xFA,
                facial_hair: 0xF9,
            }))
        )
        .unwrap(),
        customize_success
    );
    assert_every_strict_prefix_fails(&customize_failure, SmsgCharCustomize::decode_body);
    assert_every_strict_prefix_fails(&customize_success, SmsgCharCustomize::decode_body);
}

#[test]
fn faction_reply_fields_follow_server_wire_order_and_services_match_literals() {
    let faction_request = fixture(include_str!(
        "fixtures/spec_015/cmsg-char-faction-change.hex"
    ));
    let faction = CmsgCharFactionChange::decode_body(&faction_request).unwrap();
    assert_eq!(faction.fields().character.value(), 0xF123_4567_89AB_CDEF);
    assert_eq!(faction.fields().name.as_bytes(), b"Nm");
    assert_eq!(
        [
            faction.fields().gender,
            faction.fields().skin_color,
            faction.fields().hair_color,
            faction.fields().hair_style,
            faction.fields().facial_hair,
            faction.fields().face,
            faction.fields().race
        ],
        [0xFE, 0xFD, 0xFC, 0xFB, 0xFA, 0xF9, 0xF8]
    );
    let faction_fields = CharacterFactionChangeFields {
        character: Guid::new(0xF123_4567_89AB_CDEF),
        name: wire_string(b"Nm"),
        gender: 0xFE,
        skin_color: 0xFD,
        hair_color: 0xFC,
        hair_style: 0xFB,
        facial_hair: 0xFA,
        face: 0xF9,
        race: 0xF8,
    };
    assert_exact_sized_body!(
        CmsgCharFactionChange::new(faction_fields.clone()),
        faction_request
    );
    assert_every_strict_prefix_fails(&faction_request, CmsgCharFactionChange::decode_body);
    let race_request = fixture(include_str!("fixtures/spec_015/cmsg-char-race-change.hex"));
    let race = CmsgCharRaceChange::decode_body(&race_request).unwrap();
    assert_eq!(race.fields(), faction.fields());
    assert_exact_sized_body!(CmsgCharRaceChange::new(faction_fields), race_request);
    assert_every_strict_prefix_fails(&race_request, CmsgCharRaceChange::decode_body);

    let faction_failure = fixture(include_str!(
        "fixtures/spec_015/smsg-char-faction-change-failure.hex"
    ));
    let decoded_failure = SmsgCharFactionChange::decode_body(&faction_failure).unwrap();
    assert_eq!(decoded_failure.result().value(), 4);
    assert!(decoded_failure.success().is_none());
    assert_eq!(decoded_failure.encode_body().unwrap(), faction_failure);
    assert_exact_sized_body!(
        SmsgCharFactionChange::try_new(CharacterServiceResult::new(4), None).unwrap(),
        faction_failure
    );
    let faction_success = fixture(include_str!(
        "fixtures/spec_015/smsg-char-faction-change-success.hex"
    ));
    let decoded_success = SmsgCharFactionChange::decode_body(&faction_success).unwrap();
    assert_eq!(
        decoded_success
            .success()
            .unwrap()
            .fields()
            .character
            .value(),
        0xF123_4567_89AB_CDEF
    );
    assert_eq!(
        decoded_success.success().unwrap().fields().name.as_bytes(),
        b"FF"
    );
    assert_eq!(decoded_success.success().unwrap().fields().gender, 0xFE);
    assert_eq!(decoded_success.success().unwrap().fields().skin_color, 0xFD);
    assert_eq!(decoded_success.success().unwrap().fields().face, 0xFC);
    assert_eq!(decoded_success.success().unwrap().fields().hair_style, 0xFB);
    assert_eq!(decoded_success.success().unwrap().fields().hair_color, 0xFA);
    assert_eq!(
        decoded_success.success().unwrap().fields().facial_hair,
        0xF9
    );
    assert_eq!(decoded_success.success().unwrap().fields().race, 0xF8);
    assert_eq!(decoded_success.encode_body().unwrap(), faction_success);
    assert_every_strict_prefix_fails(&faction_failure, SmsgCharFactionChange::decode_body);
    assert_every_strict_prefix_fails(&faction_success, SmsgCharFactionChange::decode_body);

    let fields = CharacterFactionChangeDataFields {
        character: Guid::new(0xF123_4567_89AB_CDEF),
        name: wire_string(b"FF"),
        gender: 0xFE,
        skin_color: 0xFD,
        face: 0xFC,
        hair_style: 0xFB,
        hair_color: 0xFA,
        facial_hair: 0xF9,
        race: 0xF8,
    };
    let result = SmsgCharFactionChange::try_new(
        CharacterServiceResult::new(0),
        Some(CharacterFactionChangeData::new(fields)),
    )
    .unwrap();
    assert_exact_sized_body!(result, faction_success);
}

const CLIENT_FRAME_CASES: [(u32, u32, &str, usize); 10] = [
    (
        CmsgCharCreate::OPCODE,
        0x0036,
        include_str!("fixtures/spec_015/cmsg-char-create.hex"),
        11,
    ),
    (
        CmsgCharEnum::OPCODE,
        0x0037,
        include_str!("fixtures/spec_015/cmsg-char-enum-empty.hex"),
        0,
    ),
    (
        CmsgCharDelete::OPCODE,
        0x0038,
        include_str!("fixtures/spec_015/cmsg-char-delete.hex"),
        8,
    ),
    (
        CmsgPlayerLogin::OPCODE,
        0x003D,
        include_str!("fixtures/spec_015/cmsg-player-login.hex"),
        8,
    ),
    (
        CmsgCharRename::OPCODE,
        0x02C7,
        include_str!("fixtures/spec_015/cmsg-char-rename.hex"),
        11,
    ),
    (
        CmsgRealmSplit::OPCODE,
        0x038C,
        include_str!("fixtures/spec_015/cmsg-realm-split.hex"),
        4,
    ),
    (
        CmsgAlterAppearance::OPCODE,
        0x0426,
        include_str!("fixtures/spec_015/cmsg-alter-appearance.hex"),
        12,
    ),
    (
        CmsgCharCustomize::OPCODE,
        0x0473,
        include_str!("fixtures/spec_015/cmsg-char-customize.hex"),
        17,
    ),
    (
        CmsgCharFactionChange::OPCODE,
        0x04D9,
        include_str!("fixtures/spec_015/cmsg-char-faction-change.hex"),
        18,
    ),
    (
        CmsgCharRaceChange::OPCODE,
        0x04F8,
        include_str!("fixtures/spec_015/cmsg-char-race-change.hex"),
        18,
    ),
];

const SERVER_FRAME_CASES: [(u16, u16, &str, usize); 12] = [
    (
        SmsgCharCreate::OPCODE,
        0x003A,
        include_str!("fixtures/spec_015/smsg-char-create.hex"),
        1,
    ),
    (
        SmsgCharEnum::OPCODE,
        0x003B,
        include_str!("fixtures/spec_015/smsg-char-enum-two.hex"),
        545,
    ),
    (
        SmsgCharDelete::OPCODE,
        0x003C,
        include_str!("fixtures/spec_015/smsg-char-delete.hex"),
        1,
    ),
    (
        SmsgCharacterLoginFailed::OPCODE,
        0x0041,
        include_str!("fixtures/spec_015/smsg-character-login-failed.hex"),
        1,
    ),
    (
        SmsgInvalidPromotionCode::OPCODE,
        0x01E7,
        include_str!("fixtures/spec_015/smsg-invalid-promotion-code.hex"),
        0,
    ),
    (
        SmsgLoginVerifyWorld::OPCODE,
        0x0236,
        include_str!("fixtures/spec_015/smsg-login-verify-world.hex"),
        20,
    ),
    (
        SmsgCharRename::OPCODE,
        0x02C8,
        include_str!("fixtures/spec_015/smsg-char-rename-success.hex"),
        12,
    ),
    (
        SmsgRealmSplit::OPCODE,
        0x038B,
        include_str!("fixtures/spec_015/smsg-realm-split.hex"),
        11,
    ),
    (
        SmsgEnableBarberShop::OPCODE,
        0x0427,
        include_str!("fixtures/spec_015/smsg-enable-barber-shop.hex"),
        0,
    ),
    (
        SmsgBarberShopResult::OPCODE,
        0x0428,
        include_str!("fixtures/spec_015/smsg-barber-shop-result.hex"),
        4,
    ),
    (
        SmsgCharCustomize::OPCODE,
        0x0474,
        include_str!("fixtures/spec_015/smsg-char-customize-success.hex"),
        18,
    ),
    (
        SmsgCharFactionChange::OPCODE,
        0x04DA,
        include_str!("fixtures/spec_015/smsg-char-faction-change-success.hex"),
        19,
    ),
];

#[test]
fn every_message_has_exact_opcode_width_direction_and_frame_length() {
    for (opcode, expected_opcode, text, body_len) in CLIENT_FRAME_CASES {
        assert_eq!(opcode, expected_opcode);
        let body = fixture(text);
        assert_eq!(body.len(), body_len);
        let prepared = PreparedClientFrame::new(ClientOpcode::new(opcode), &body).unwrap();
        let mut expected = u16::try_from(body_len + 4).unwrap().to_be_bytes().to_vec();
        expected.extend_from_slice(&expected_opcode.to_le_bytes());
        expected.extend_from_slice(&body);
        assert_eq!(prepared.as_bytes(), expected);
        assert_eq!(prepared.wire_len(), body_len + 6);
        let frame = decode_client_frame(prepared.as_bytes()).unwrap();
        assert_eq!(frame.opcode().value(), expected_opcode);
        assert_eq!(frame.body(), body);
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())),
            Err(OpcodeError::WrongDirection { .. })
        ));
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented
        );
    }
    for (opcode, expected_opcode, text, body_len) in SERVER_FRAME_CASES {
        assert_eq!(opcode, expected_opcode);
        let body = fixture(text);
        assert_eq!(body.len(), body_len);
        let prepared = PreparedServerFrame::new(ServerOpcode::new(opcode), &body).unwrap();
        let mut expected = u16::try_from(body_len + 2).unwrap().to_be_bytes().to_vec();
        expected.extend_from_slice(&expected_opcode.to_le_bytes());
        expected.extend_from_slice(&body);
        assert_eq!(prepared.as_bytes(), expected);
        assert_eq!(prepared.wire_len(), body_len + 4);
        let frame = decode_server_frame(prepared.as_bytes()).unwrap();
        assert_eq!(frame.opcode().value(), expected_opcode);
        assert_eq!(frame.body(), body);
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::WrongDirection { .. })
        ));
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented
        );
    }
    assert!(resolve_server_opcode(ServerOpcode::new(0x0338)).is_err());
    assert!(resolve_server_opcode(ServerOpcode::new(0x0339)).is_err());
    assert!(resolve_client_opcode(ClientOpcode::new(0x050C)).is_err());

    let mut trailing = fixture(include_str!("fixtures/spec_015/cmsg-char-enum-empty.hex"));
    trailing.push(0xEE);
    assert!(CmsgCharEnum::decode_body(&trailing).is_err());
    let mut trailing_empty_result = fixture(include_str!(
        "fixtures/spec_015/smsg-invalid-promotion-code.hex"
    ));
    trailing_empty_result.push(0xEE);
    assert!(SmsgInvalidPromotionCode::decode_body(&trailing_empty_result).is_err());
    let mut trailing_enabled = fixture(include_str!(
        "fixtures/spec_015/smsg-enable-barber-shop.hex"
    ));
    trailing_enabled.push(0xEE);
    assert!(SmsgEnableBarberShop::decode_body(&trailing_enabled).is_err());
}

#[test]
fn char_create_preserves_nonzero_outfit_instead_of_treating_it_as_reserved() {
    let bytes = fixture(include_str!(
        "fixtures/spec_015/cmsg-char-create-raw-outfit.hex"
    ));
    let fields = CharCreateFields {
        name: wire_string(b"X"),
        race: 0xFE,
        class: 0xFD,
        gender: 0xFC,
        skin_color: 0xFB,
        face: 0xFA,
        hair_style: 0xF9,
        hair_color: 0xF8,
        facial_hair: 0xF7,
        outfit_id: 0xA5,
    };
    assert_eq!(
        CmsgCharCreate::decode_body(&bytes).unwrap().fields(),
        &fields
    );
    assert_exact_sized_body!(CmsgCharCreate::new(fields.clone()), bytes);
    assert_every_strict_prefix_fails(&bytes, CmsgCharCreate::decode_body);
    for outfit_id in 0..=u8::MAX {
        let mut expected = bytes.clone();
        *expected.last_mut().unwrap() = outfit_id;
        let mut raw_fields = fields.clone();
        raw_fields.outfit_id = outfit_id;
        assert_eq!(
            CmsgCharCreate::decode_body(&expected).unwrap().fields(),
            &raw_fields
        );
        assert_exact_sized_body!(CmsgCharCreate::new(raw_fields), expected);
    }
}

#[test]
fn every_service_result_enforces_its_selected_tail_and_preserves_unknown_failures() {
    let rename_data = CharacterRenameData::new(Guid::new(0), wire_string(b""));
    let customize_data = CharacterCustomizeData::new(CharacterCustomizeDataFields {
        character: Guid::new(0),
        name: wire_string(b""),
        gender: 0,
        skin_color: 0,
        face: 0,
        hair_style: 0,
        hair_color: 0,
        facial_hair: 0,
    });
    let faction_data = CharacterFactionChangeData::new(CharacterFactionChangeDataFields {
        character: Guid::new(0),
        name: wire_string(b""),
        gender: 0,
        skin_color: 0,
        face: 0,
        hair_style: 0,
        hair_color: 0,
        facial_hair: 0,
        race: 0,
    });
    for raw in 0..=u8::MAX {
        let result = CharacterServiceResult::new(raw);
        macro_rules! check_selected_tail {
            ($codec:ty, $data:expr, $success_len:expr) => {{
                let absent = <$codec>::try_new(result, None);
                let present = <$codec>::try_new(result, Some($data.clone()));
                if raw == 0 {
                    assert!(matches!(absent, Err(CharacterError::ServiceTailMismatch {
                        result: 0, has_data: false,
                    })));
                    assert_eq!(present.unwrap().encode_body().unwrap(), vec![0; $success_len]);
                    assert!(<$codec>::decode_body(&[0]).is_err());
                } else {
                    assert!(matches!(present, Err(CharacterError::ServiceTailMismatch {
                        result: value, has_data: true,
                    }) if value == raw));
                    assert_eq!(absent.unwrap().encode_body().unwrap(), [raw]);
                    let decoded = <$codec>::decode_body(&[raw]).unwrap();
                    assert_eq!(decoded.result().value(), raw);
                    assert!(decoded.success().is_none());
                    assert!(<$codec>::decode_body(&[raw, 0]).is_err());
                }
            }};
        }
        check_selected_tail!(SmsgCharRename, rename_data, 10);
        check_selected_tail!(SmsgCharCustomize, customize_data, 16);
        check_selected_tail!(SmsgCharFactionChange, faction_data, 17);
    }
}

#[test]
fn missing_name_terminators_and_equipment_cardinality_are_rejected() {
    macro_rules! check_missing_terminator {
        ($codec:ty, $path:literal, $name_start:expr) => {{
            let mut bytes = fixture(include_str!($path));
            bytes[$name_start..].fill(0xFF);
            assert!(
                matches!(
                    <$codec>::decode_body(&bytes),
                    Err(CharacterError::Read(
                        wrath_protocol::codec::ReadError::MissingTerminator { .. }
                    ))
                ),
                stringify!($codec)
            );
        }};
    }
    check_missing_terminator!(CmsgCharCreate, "fixtures/spec_015/cmsg-char-create.hex", 0);
    check_missing_terminator!(SmsgCharEnum, "fixtures/spec_015/smsg-char-enum-two.hex", 9);
    check_missing_terminator!(CmsgCharRename, "fixtures/spec_015/cmsg-char-rename.hex", 8);
    check_missing_terminator!(
        SmsgCharRename,
        "fixtures/spec_015/smsg-char-rename-success.hex",
        9
    );
    check_missing_terminator!(SmsgRealmSplit, "fixtures/spec_015/smsg-realm-split.hex", 8);
    check_missing_terminator!(
        CmsgCharCustomize,
        "fixtures/spec_015/cmsg-char-customize.hex",
        8
    );
    check_missing_terminator!(
        SmsgCharCustomize,
        "fixtures/spec_015/smsg-char-customize-success.hex",
        9
    );
    check_missing_terminator!(
        CmsgCharFactionChange,
        "fixtures/spec_015/cmsg-char-faction-change.hex",
        8
    );
    check_missing_terminator!(
        CmsgCharRaceChange,
        "fixtures/spec_015/cmsg-char-race-change.hex",
        8
    );
    check_missing_terminator!(
        SmsgCharFactionChange,
        "fixtures/spec_015/smsg-char-faction-change-success.hex",
        9
    );

    let bytes = fixture(include_str!("fixtures/spec_015/smsg-char-enum-two.hex"));
    let mut one_record = bytes[..272].to_vec();
    one_record[0] = 1;
    assert_eq!(
        SmsgCharEnum::decode_body(&one_record)
            .unwrap()
            .characters()
            .len(),
        1
    );
    let mut missing_slot = one_record.clone();
    missing_slot.truncate(missing_slot.len() - 9);
    assert!(SmsgCharEnum::decode_body(&missing_slot).is_err());
    one_record.extend_from_slice(&[0; 9]);
    assert!(matches!(
        SmsgCharEnum::decode_body(&one_record),
        Err(CharacterError::Read(
            wrath_protocol::codec::ReadError::TrailingBytes { remaining: 9, .. }
        ))
    ));
}

macro_rules! check_codec {
    ($codec:ty, $input:ident) => {
        if let Ok(decoded) = <$codec>::decode_body(&$input) {
            assert_eq!(decoded.encode_body().unwrap(), $input);
        }
    };
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn structured_creation_preserves_raw_names_and_all_nine_identifiers(
        name in proptest::collection::vec(1_u8..=u8::MAX, 0..64),
        identifiers in any::<[u8; 9]>(),
    ) {
        let message = CmsgCharCreate::new(CharCreateFields {
            name: WireCString::try_from(name.clone()).unwrap(),
            race: identifiers[0], class: identifiers[1], gender: identifiers[2],
            skin_color: identifiers[3], face: identifiers[4], hair_style: identifiers[5],
            hair_color: identifiers[6], facial_hair: identifiers[7], outfit_id: identifiers[8],
        });
        let mut expected = name;
        expected.push(0);
        expected.extend_from_slice(&identifiers);
        prop_assert_eq!(message.encoded_body_len().unwrap(), expected.len());
        prop_assert_eq!(&message.encode_body().unwrap(), &expected);
        prop_assert_eq!(CmsgCharCreate::decode_body(&expected).unwrap(), message);
    }

    #[test]
    fn structured_enumeration_reaches_nested_records_and_equipment(
        records in proptest::collection::vec((
            any::<u64>(), proptest::collection::vec(1_u8..=u8::MAX, 0..64),
            any::<[u8; 10]>(), any::<[u32; 11]>(), any::<[(u32, u8, u32); 23]>(),
        ), 0..5),
    ) {
        let characters = records.into_iter().map(|(guid, name, ids, words, equipment)| {
            CharacterRecord::new(CharacterRecordFields {
                guid: Guid::new(guid), name: WireCString::try_from(name).unwrap(),
                race: ids[0], class: ids[1], gender: ids[2], skin: ids[3], face: ids[4],
                hair_style: ids[5], hair_color: ids[6], facial_hair: ids[7], level: ids[8],
                first_login: ids[9], area: words[0], map: words[1],
                position: Vector3::new([words[2], words[3], words[4]].map(F32Bits::from_bits)),
                guild_id: words[5], flags: words[6], recustomization_flags: words[7],
                pet_display_id: words[8], pet_level: words[9], pet_family: words[10],
                equipment: equipment.map(|(display, kind, enchantment)| {
                    CharacterEquipment::new(display, kind, enchantment)
                }),
            })
        }).collect();
        let message = SmsgCharEnum::try_new(characters).unwrap();
        let bytes = message.encode_body().unwrap();
        prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgCharEnum::decode_body(&bytes).unwrap(), message);
        let mut impossible_count = bytes;
        impossible_count[0] = u8::MAX;
        prop_assert!(matches!(SmsgCharEnum::decode_body(&impossible_count),
            Err(CharacterError::CharacterCountInfeasible { .. })), "infeasible count accepted");
    }

    #[test]
    fn structured_services_reach_success_tails_and_both_request_orders(
        guid in any::<u64>(), name in proptest::collection::vec(1_u8..=u8::MAX, 0..64),
        ids in any::<[u8; 7]>(), success in any::<bool>(), failure in 1_u8..=u8::MAX,
    ) {
        let result = CharacterServiceResult::new(if success { 0 } else { failure });
        let name = WireCString::try_from(name).unwrap();
        let character = Guid::new(guid);
        let customize_fields = CharacterCustomizeDataFields {
            character, name: name.clone(), gender: ids[0], skin_color: ids[1],
            face: ids[2], hair_style: ids[3], hair_color: ids[4], facial_hair: ids[5],
        };
        let faction_fields = CharacterFactionChangeDataFields {
            character, name: name.clone(), gender: ids[0], skin_color: ids[1],
            face: ids[2], hair_style: ids[3], hair_color: ids[4], facial_hair: ids[5], race: ids[6],
        };
        let rename = SmsgCharRename::try_new(result,
            success.then(|| CharacterRenameData::new(character, name.clone()))).unwrap();
        let customize = SmsgCharCustomize::try_new(result,
            success.then(|| CharacterCustomizeData::new(customize_fields))).unwrap();
        let faction = SmsgCharFactionChange::try_new(result,
            success.then(|| CharacterFactionChangeData::new(faction_fields))).unwrap();
        macro_rules! check_structured_body {
            ($codec:ty, $value:expr) => {{
                let message = $value;
                let bytes = message.encode_body().unwrap();
                prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
                prop_assert_eq!(<$codec>::decode_body(&bytes).unwrap(), message);
            }};
        }
        check_structured_body!(SmsgCharRename, rename);
        check_structured_body!(SmsgCharCustomize, customize);
        check_structured_body!(SmsgCharFactionChange, faction);
        check_structured_body!(CmsgCharCustomize, CmsgCharCustomize::new(CharacterAppearanceRequestFields {
            character, name: name.clone(), gender: ids[0], skin_color: ids[1],
            face: ids[2], hair_style: ids[3], hair_color: ids[4], facial_hair: ids[5],
        }));
        let fields = CharacterFactionChangeFields {
            character, name, gender: ids[0], skin_color: ids[1],
            face: ids[2], hair_style: ids[3], hair_color: ids[4], facial_hair: ids[5], race: ids[6],
        };
        check_structured_body!(CmsgCharFactionChange, CmsgCharFactionChange::new(fields.clone()));
        check_structured_body!(CmsgCharRaceChange, CmsgCharRaceChange::new(fields));
    }

    #[test]
    fn arbitrary_character_bodies_never_panic(input in proptest::collection::vec(any::<u8>(), 0..1024)) {
        check_codec!(CmsgCharCreate, input);
        check_codec!(CmsgCharEnum, input);
        check_codec!(CmsgCharDelete, input);
        check_codec!(SmsgCharCreate, input);
        check_codec!(SmsgCharEnum, input);
        check_codec!(SmsgCharDelete, input);
        check_codec!(CmsgPlayerLogin, input);
        check_codec!(SmsgCharacterLoginFailed, input);
        check_codec!(SmsgInvalidPromotionCode, input);
        check_codec!(SmsgLoginVerifyWorld, input);
        check_codec!(CmsgCharRename, input);
        check_codec!(SmsgCharRename, input);
        check_codec!(SmsgRealmSplit, input);
        check_codec!(CmsgRealmSplit, input);
        check_codec!(CmsgAlterAppearance, input);
        check_codec!(SmsgEnableBarberShop, input);
        check_codec!(SmsgBarberShopResult, input);
        check_codec!(CmsgCharCustomize, input);
        check_codec!(SmsgCharCustomize, input);
        check_codec!(CmsgCharFactionChange, input);
        check_codec!(SmsgCharFactionChange, input);
        check_codec!(CmsgCharRaceChange, input);
    }
}
