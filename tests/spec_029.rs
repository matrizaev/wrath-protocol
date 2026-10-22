//! Public codec tests and independent byte fixtures for SPEC-029.

use proptest::prelude::{any, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::types::{F32Bits, Guid, Vector3, WireSizedNul};
use wrath_protocol::world::messages::death::{
    CmsgHearthAndResurrect, CmsgReclaimCorpse, CmsgResurrectResponse, CmsgSelfRes,
    CmsgSpiritHealerActivate, DeathError, SmsgCorpseReclaimDelay, SmsgDeathReleaseLoc,
    SmsgForcedDeathUpdate, SmsgPreResurrect, SmsgResurrectFailed, SmsgResurrectRequest,
    SmsgSpiritHealerConfirm,
};

#[expect(clippy::unwrap_used, reason = "checked-in fixture bytes are valid hex")]
fn bytes(fixture: &str) -> Vec<u8> {
    fixture
        .split_ascii_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed fixtures must decode and re-encode"
)]
fn check<T>(
    fixture: &str,
    decode: fn(&[u8]) -> Result<T, DeathError>,
    encode: fn(&T) -> Result<Vec<u8>, DeathError>,
) where
    T: std::fmt::Debug + PartialEq,
{
    let expected = bytes(fixture);
    let message = decode(&expected).unwrap();
    assert_eq!(encode(&message).unwrap(), expected);
}

#[expect(
    clippy::unwrap_used,
    reason = "independently constructed values and fixture bytes are valid"
)]
fn check_write<T>(
    fixture: &str,
    message: &T,
    encode: fn(&T) -> Result<Vec<u8>, DeathError>,
    encoded_body_len: fn(&T) -> Result<usize, DeathError>,
) {
    let expected = bytes(fixture);
    assert_eq!(encode(message).unwrap(), expected);
    assert_eq!(encoded_body_len(message).unwrap(), expected.len());
}

#[expect(
    clippy::indexing_slicing,
    reason = "prefix ends range only within fixture length"
)]
fn every_strict_prefix_fails<T>(fixture: &str, decode: fn(&[u8]) -> Result<T, DeathError>) {
    let expected = bytes(fixture);
    for end in 0..expected.len() {
        assert!(decode(&expected[..end]).is_err(), "prefix length {end}");
    }
}

fn appended_byte_fails<T>(fixture: &str, decode: fn(&[u8]) -> Result<T, DeathError>) {
    let mut input = bytes(fixture);
    input.push(0xA5);
    assert!(decode(&input).is_err());
}

#[expect(
    clippy::unwrap_used,
    reason = "successful arbitrary-input decodes must re-encode and decode"
)]
fn check_arbitrary_body<T>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, DeathError>,
    encode: fn(&T) -> Result<Vec<u8>, DeathError>,
) where
    T: std::fmt::Debug + PartialEq,
{
    if let Ok(message) = decode(input) {
        let encoded = encode(&message).unwrap();
        assert_eq!(decode(&encoded).unwrap(), message);
    }
}

#[test]
fn pre_resurrect_accepts_selected_zero_octet_and_canonicalizes_on_write() {
    let fixture = include_str!("fixtures/spec_029/pre-resurrect-selected-zero-octet.hex");
    let input = bytes(fixture);
    let message = SmsgPreResurrect::decode_body(&input).unwrap();
    assert_eq!(message.player, Guid::new(0));
    assert_eq!(
        SmsgPreResurrect::encode_body(&message).unwrap(),
        bytes(include_str!(
            "fixtures/spec_029/pre-resurrect-zero-packed-guid.hex"
        ))
    );
    every_strict_prefix_fails(fixture, SmsgPreResurrect::decode_body);
    appended_byte_fails(fixture, SmsgPreResurrect::decode_body);
}

#[test]
fn independent_literals_cover_every_admitted_spec_029_body() {
    check(
        include_str!("fixtures/spec_029/request-native-normal-15.hex"),
        SmsgResurrectRequest::decode_body,
        SmsgResurrectRequest::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/request-native-raw-flags.hex"),
        SmsgResurrectRequest::decode_body,
        SmsgResurrectRequest::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"),
        SmsgResurrectRequest::decode_body,
        SmsgResurrectRequest::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"),
        CmsgResurrectResponse::decode_body,
        CmsgResurrectResponse::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/resurrect-response-status-max.hex"),
        CmsgResurrectResponse::decode_body,
        CmsgResurrectResponse::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/reclaim-corpse-full-guid.hex"),
        CmsgReclaimCorpse::decode_body,
        CmsgReclaimCorpse::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/reclaim-corpse-guid-max.hex"),
        CmsgReclaimCorpse::decode_body,
        CmsgReclaimCorpse::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/spirit-healer-activate-full-guid.hex"),
        CmsgSpiritHealerActivate::decode_body,
        CmsgSpiritHealerActivate::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/spirit-healer-confirm-full-guid.hex"),
        SmsgSpiritHealerConfirm::decode_body,
        SmsgSpiritHealerConfirm::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"),
        SmsgCorpseReclaimDelay::decode_body,
        SmsgCorpseReclaimDelay::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-zero.hex"),
        SmsgCorpseReclaimDelay::decode_body,
        SmsgCorpseReclaimDelay::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-u32-max.hex"),
        SmsgCorpseReclaimDelay::decode_body,
        SmsgCorpseReclaimDelay::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/self-res-empty.hex"),
        CmsgSelfRes::decode_body,
        CmsgSelfRes::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/death-release-location-clear-sentinel.hex"),
        SmsgDeathReleaseLoc::decode_body,
        SmsgDeathReleaseLoc::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/death-release-location-raw-f32-words.hex"),
        SmsgDeathReleaseLoc::decode_body,
        SmsgDeathReleaseLoc::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/forced-death-update-empty.hex"),
        SmsgForcedDeathUpdate::decode_body,
        SmsgForcedDeathUpdate::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/pre-resurrect-packed-guid.hex"),
        SmsgPreResurrect::decode_body,
        SmsgPreResurrect::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/pre-resurrect-zero-packed-guid.hex"),
        SmsgPreResurrect::decode_body,
        SmsgPreResurrect::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/pre-resurrect-guid-u64-max.hex"),
        SmsgPreResurrect::decode_body,
        SmsgPreResurrect::encode_body,
    );
    check(
        include_str!("fixtures/spec_029/hearth-and-resurrect-empty.hex"),
        CmsgHearthAndResurrect::decode_body,
        CmsgHearthAndResurrect::encode_body,
    );
}

#[test]
fn decoded_public_fields_match_independent_literal_values() {
    let request = SmsgResurrectRequest::decode_body(&bytes(include_str!(
        "fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"
    )))
    .unwrap();
    assert_eq!(request.guid, Guid::new(0x0102_0304_0506_0708));
    assert_eq!(request.name.as_bytes(), b"A");
    assert_eq!(request.sickness, 0xFE);
    assert_eq!(request.timer, 0x80);

    let response = CmsgResurrectResponse::decode_body(&bytes(include_str!(
        "fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"
    )))
    .unwrap();
    assert_eq!(response.guid, Guid::new(0x1122_3344_5566_7788));
    assert_eq!(response.status, 0xFE);

    let reclaim = CmsgReclaimCorpse::decode_body(&bytes(include_str!(
        "fixtures/spec_029/reclaim-corpse-full-guid.hex"
    )))
    .unwrap();
    assert_eq!(reclaim.guid, Guid::new(0x0102_0304_0506_0708));

    let activation = CmsgSpiritHealerActivate::decode_body(&bytes(include_str!(
        "fixtures/spec_029/spirit-healer-activate-full-guid.hex"
    )))
    .unwrap();
    assert_eq!(activation.guid, Guid::new(0x8877_6655_4433_2211));

    let confirmation = SmsgSpiritHealerConfirm::decode_body(&bytes(include_str!(
        "fixtures/spec_029/spirit-healer-confirm-full-guid.hex"
    )))
    .unwrap();
    assert_eq!(confirmation.guid, Guid::new(0x8000_0000_1234_5678));

    let delay = SmsgCorpseReclaimDelay::decode_body(&bytes(include_str!(
        "fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"
    )))
    .unwrap();
    assert_eq!(delay.delay_milliseconds, 0x1234_5678);

    let location = SmsgDeathReleaseLoc::decode_body(&bytes(include_str!(
        "fixtures/spec_029/death-release-location-raw-f32-words.hex"
    )))
    .unwrap();
    assert_eq!(location.map, 0x1234_5678);
    assert_eq!(
        location.position.components(),
        &[
            F32Bits::from_bits(0x7FC1_2345),
            F32Bits::from_bits(0x8000_0000),
            F32Bits::from_bits(0x3F80_0000),
        ]
    );

    let pre_resurrect = SmsgPreResurrect::decode_body(&bytes(include_str!(
        "fixtures/spec_029/pre-resurrect-packed-guid.hex"
    )))
    .unwrap();
    assert_eq!(pre_resurrect.player, Guid::new(0x0000_0000_0000_A201));

    assert_eq!(
        CmsgSelfRes::decode_body(&bytes(include_str!("fixtures/spec_029/self-res-empty.hex")))
            .unwrap(),
        CmsgSelfRes::new()
    );
    assert_eq!(
        SmsgForcedDeathUpdate::decode_body(&bytes(include_str!(
            "fixtures/spec_029/forced-death-update-empty.hex"
        )))
        .unwrap(),
        SmsgForcedDeathUpdate::new()
    );
    assert_eq!(
        CmsgHearthAndResurrect::decode_body(&bytes(include_str!(
            "fixtures/spec_029/hearth-and-resurrect-empty.hex"
        )))
        .unwrap(),
        CmsgHearthAndResurrect::new()
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "construct expected values independently for every admitted layout"
)]
fn independently_constructed_values_match_exact_wire_literals() {
    let normal = SmsgResurrectRequest {
        guid: Guid::new(0),
        name: WireSizedNul::try_from(Vec::new()).unwrap(),
        sickness: 0,
        timer: 0,
    };
    check_write(
        include_str!("fixtures/spec_029/request-native-normal-15.hex"),
        &normal,
        SmsgResurrectRequest::encode_body,
        SmsgResurrectRequest::encoded_body_len,
    );
    let raw_flags = SmsgResurrectRequest {
        guid: Guid::new(0),
        name: WireSizedNul::try_from(Vec::new()).unwrap(),
        sickness: 0xFE,
        timer: 0x80,
    };
    check_write(
        include_str!("fixtures/spec_029/request-native-raw-flags.hex"),
        &raw_flags,
        SmsgResurrectRequest::encode_body,
        SmsgResurrectRequest::encoded_body_len,
    );
    let named = SmsgResurrectRequest {
        guid: Guid::new(0x0102_0304_0506_0708),
        name: WireSizedNul::try_from(vec![b'A']).unwrap(),
        sickness: 0xFE,
        timer: 0x80,
    };
    check_write(
        include_str!("fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"),
        &named,
        SmsgResurrectRequest::encode_body,
        SmsgResurrectRequest::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"),
        &CmsgResurrectResponse {
            guid: Guid::new(0x1122_3344_5566_7788),
            status: 0xFE,
        },
        CmsgResurrectResponse::encode_body,
        CmsgResurrectResponse::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/resurrect-response-status-max.hex"),
        &CmsgResurrectResponse {
            guid: Guid::new(0),
            status: u8::MAX,
        },
        CmsgResurrectResponse::encode_body,
        CmsgResurrectResponse::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/reclaim-corpse-full-guid.hex"),
        &CmsgReclaimCorpse {
            guid: Guid::new(0x0102_0304_0506_0708),
        },
        CmsgReclaimCorpse::encode_body,
        CmsgReclaimCorpse::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/reclaim-corpse-guid-max.hex"),
        &CmsgReclaimCorpse {
            guid: Guid::new(u64::MAX),
        },
        CmsgReclaimCorpse::encode_body,
        CmsgReclaimCorpse::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/spirit-healer-activate-full-guid.hex"),
        &CmsgSpiritHealerActivate {
            guid: Guid::new(0x8877_6655_4433_2211),
        },
        CmsgSpiritHealerActivate::encode_body,
        CmsgSpiritHealerActivate::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/spirit-healer-confirm-full-guid.hex"),
        &SmsgSpiritHealerConfirm {
            guid: Guid::new(0x8000_0000_1234_5678),
        },
        SmsgSpiritHealerConfirm::encode_body,
        SmsgSpiritHealerConfirm::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"),
        &SmsgCorpseReclaimDelay {
            delay_milliseconds: 0x1234_5678,
        },
        SmsgCorpseReclaimDelay::encode_body,
        SmsgCorpseReclaimDelay::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-zero.hex"),
        &SmsgCorpseReclaimDelay {
            delay_milliseconds: 0,
        },
        SmsgCorpseReclaimDelay::encode_body,
        SmsgCorpseReclaimDelay::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-u32-max.hex"),
        &SmsgCorpseReclaimDelay {
            delay_milliseconds: u32::MAX,
        },
        SmsgCorpseReclaimDelay::encode_body,
        SmsgCorpseReclaimDelay::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/self-res-empty.hex"),
        &CmsgSelfRes::new(),
        CmsgSelfRes::encode_body,
        CmsgSelfRes::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/death-release-location-clear-sentinel.hex"),
        &SmsgDeathReleaseLoc {
            map: u32::MAX,
            position: Vector3::new([
                F32Bits::from_bits(0),
                F32Bits::from_bits(0),
                F32Bits::from_bits(0),
            ]),
        },
        SmsgDeathReleaseLoc::encode_body,
        SmsgDeathReleaseLoc::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/death-release-location-raw-f32-words.hex"),
        &SmsgDeathReleaseLoc {
            map: 0x1234_5678,
            position: Vector3::new([
                F32Bits::from_bits(0x7FC1_2345),
                F32Bits::from_bits(0x8000_0000),
                F32Bits::from_bits(0x3F80_0000),
            ]),
        },
        SmsgDeathReleaseLoc::encode_body,
        SmsgDeathReleaseLoc::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/forced-death-update-empty.hex"),
        &SmsgForcedDeathUpdate::new(),
        SmsgForcedDeathUpdate::encode_body,
        SmsgForcedDeathUpdate::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/pre-resurrect-packed-guid.hex"),
        &SmsgPreResurrect {
            player: Guid::new(0x0000_0000_0000_A201),
        },
        SmsgPreResurrect::encode_body,
        SmsgPreResurrect::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/pre-resurrect-zero-packed-guid.hex"),
        &SmsgPreResurrect {
            player: Guid::new(0),
        },
        SmsgPreResurrect::encode_body,
        SmsgPreResurrect::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/pre-resurrect-guid-u64-max.hex"),
        &SmsgPreResurrect {
            player: Guid::new(u64::MAX),
        },
        SmsgPreResurrect::encode_body,
        SmsgPreResurrect::encoded_body_len,
    );
    check_write(
        include_str!("fixtures/spec_029/hearth-and-resurrect-empty.hex"),
        &CmsgHearthAndResurrect::new(),
        CmsgHearthAndResurrect::encode_body,
        CmsgHearthAndResurrect::encoded_body_len,
    );
}

#[test]
fn every_truncation_point_and_forbidden_suffix_is_rejected() {
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/request-native-normal-15.hex"),
        SmsgResurrectRequest::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/request-native-raw-flags.hex"),
        SmsgResurrectRequest::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"),
        SmsgResurrectRequest::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"),
        CmsgResurrectResponse::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/resurrect-response-status-max.hex"),
        CmsgResurrectResponse::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/reclaim-corpse-full-guid.hex"),
        CmsgReclaimCorpse::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/reclaim-corpse-guid-max.hex"),
        CmsgReclaimCorpse::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/spirit-healer-activate-full-guid.hex"),
        CmsgSpiritHealerActivate::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/spirit-healer-confirm-full-guid.hex"),
        SmsgSpiritHealerConfirm::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"),
        SmsgCorpseReclaimDelay::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-zero.hex"),
        SmsgCorpseReclaimDelay::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-u32-max.hex"),
        SmsgCorpseReclaimDelay::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/death-release-location-clear-sentinel.hex"),
        SmsgDeathReleaseLoc::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/death-release-location-raw-f32-words.hex"),
        SmsgDeathReleaseLoc::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/pre-resurrect-packed-guid.hex"),
        SmsgPreResurrect::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/pre-resurrect-zero-packed-guid.hex"),
        SmsgPreResurrect::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_029/pre-resurrect-guid-u64-max.hex"),
        SmsgPreResurrect::decode_body,
    );
}

#[test]
fn unexpected_trailing_bytes_are_rejected_for_every_admitted_shape() {
    appended_byte_fails(
        include_str!("fixtures/spec_029/request-native-normal-15.hex"),
        SmsgResurrectRequest::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"),
        CmsgResurrectResponse::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/reclaim-corpse-full-guid.hex"),
        CmsgReclaimCorpse::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/spirit-healer-activate-full-guid.hex"),
        CmsgSpiritHealerActivate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/spirit-healer-confirm-full-guid.hex"),
        SmsgSpiritHealerConfirm::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"),
        SmsgCorpseReclaimDelay::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/self-res-empty.hex"),
        CmsgSelfRes::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/death-release-location-clear-sentinel.hex"),
        SmsgDeathReleaseLoc::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/forced-death-update-empty.hex"),
        SmsgForcedDeathUpdate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/pre-resurrect-packed-guid.hex"),
        SmsgPreResurrect::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_029/hearth-and-resurrect-empty.hex"),
        CmsgHearthAndResurrect::decode_body,
    );
}

#[test]
fn resurrection_request_rejects_invalid_counts_terminators_and_tail_widths() {
    let mut zero_count = vec![0; 8];
    zero_count.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    assert!(SmsgResurrectRequest::decode_body(&zero_count).is_err());

    let mut overlong_count = vec![0; 8];
    overlong_count.extend_from_slice(&u32::MAX.to_le_bytes());
    overlong_count.extend_from_slice(&[0, 0]);
    assert!(SmsgResurrectRequest::decode_body(&overlong_count).is_err());

    let mut invalid_terminator = vec![0; 8];
    invalid_terminator.extend_from_slice(&1_u32.to_le_bytes());
    invalid_terminator.extend_from_slice(&[0x41, 0, 0]);
    assert!(SmsgResurrectRequest::decode_body(&invalid_terminator).is_err());

    let mut missing_flags = vec![0; 8];
    missing_flags.extend_from_slice(&1_u32.to_le_bytes());
    missing_flags.push(0);
    assert!(SmsgResurrectRequest::decode_body(&missing_flags).is_err());

    for suffix_length in [1, 2, 3, 5] {
        let mut malformed = bytes(include_str!(
            "fixtures/spec_029/request-native-normal-15.hex"
        ));
        malformed.extend(std::iter::repeat_n(0, suffix_length));
        assert!(SmsgResurrectRequest::decode_body(&malformed).is_err());
    }
}

#[test]
fn resurrect_request_rejects_azerothcore_no_res_timer_extension() {
    let mut body = bytes(include_str!(
        "fixtures/spec_029/request-native-normal-15.hex"
    ));
    body.extend_from_slice(&0_u32.to_le_bytes());
    assert!(SmsgResurrectRequest::decode_body(&body).is_err());
}

#[test]
fn opcode_constants_match_catalog_rows_and_keep_directions_distinct() {
    let client_opcodes: [u32; 5] = [
        CmsgResurrectResponse::OPCODE,
        CmsgReclaimCorpse::OPCODE,
        CmsgSpiritHealerActivate::OPCODE,
        CmsgSelfRes::OPCODE,
        CmsgHearthAndResurrect::OPCODE,
    ];
    assert_eq!(client_opcodes, [0x015C, 0x01D2, 0x021C, 0x02B3, 0x049C]);
    let server_opcodes: [u16; 7] = [
        SmsgResurrectRequest::OPCODE,
        SmsgSpiritHealerConfirm::OPCODE,
        SmsgResurrectFailed::OPCODE,
        SmsgCorpseReclaimDelay::OPCODE,
        SmsgDeathReleaseLoc::OPCODE,
        SmsgForcedDeathUpdate::OPCODE,
        SmsgPreResurrect::OPCODE,
    ];
    assert_eq!(
        server_opcodes,
        [0x015B, 0x0222, 0x0252, 0x0269, 0x0378, 0x037A, 0x0494]
    );
}

#[test]
fn resurrect_failed_has_valid_empty_server_body() {
    let body = bytes(include_str!("fixtures/spec_029/resurrect-failed-empty.hex"));
    let message = SmsgResurrectFailed::decode_body(&body).unwrap();

    assert_eq!(SmsgResurrectFailed::OPCODE, 0x0252);
    assert_eq!(message.encoded_body_len(), body.len());
    assert_eq!(message.encode_body().unwrap(), body);
    assert!(SmsgResurrectFailed::decode_body(&[0]).is_err());
}

proptest! {
    #[test]
    fn arbitrary_inputs_do_not_panic_and_successful_messages_reencode(
        input in proptest::collection::vec(any::<u8>(), 0..256)
    ) {
        check_arbitrary_body(&input, SmsgResurrectRequest::decode_body, SmsgResurrectRequest::encode_body);
        check_arbitrary_body(&input, CmsgResurrectResponse::decode_body, CmsgResurrectResponse::encode_body);
        check_arbitrary_body(&input, CmsgReclaimCorpse::decode_body, CmsgReclaimCorpse::encode_body);
        check_arbitrary_body(&input, CmsgSpiritHealerActivate::decode_body, CmsgSpiritHealerActivate::encode_body);
        check_arbitrary_body(&input, SmsgSpiritHealerConfirm::decode_body, SmsgSpiritHealerConfirm::encode_body);
        check_arbitrary_body(&input, SmsgCorpseReclaimDelay::decode_body, SmsgCorpseReclaimDelay::encode_body);
        check_arbitrary_body(&input, CmsgSelfRes::decode_body, CmsgSelfRes::encode_body);
        check_arbitrary_body(&input, SmsgDeathReleaseLoc::decode_body, SmsgDeathReleaseLoc::encode_body);
        check_arbitrary_body(&input, SmsgForcedDeathUpdate::decode_body, SmsgForcedDeathUpdate::encode_body);
        check_arbitrary_body(&input, SmsgPreResurrect::decode_body, SmsgPreResurrect::encode_body);
        check_arbitrary_body(&input, CmsgHearthAndResurrect::decode_body, CmsgHearthAndResurrect::encode_body);
        match SmsgResurrectFailed::decode_body(&input) {
            Ok(message) => {
                prop_assert!(input.is_empty());
                prop_assert_eq!(message.encoded_body_len(), 0);
                let encoded = message.encode_body().unwrap();
                prop_assert_eq!(encoded.as_slice(), input.as_slice());
            }
            Err(_) => prop_assert!(!input.is_empty()),
        }
    }

    #[test]
    fn generated_resurrection_requests_preserve_raw_fields(
        guid in any::<u64>(),
        name in proptest::collection::vec(any::<u8>(), 0..128),
        sickness in any::<u8>(),
        timer in any::<u8>(),
    ) {
        let message = SmsgResurrectRequest {
            guid: Guid::new(guid),
            name: WireSizedNul::try_from(name).unwrap(),
            sickness,
            timer,
        };
        let encoded = message.encode_body().unwrap();
        prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
        prop_assert_eq!(SmsgResurrectRequest::decode_body(&encoded).unwrap(), message);
    }
}
