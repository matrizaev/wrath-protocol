//! SPEC-071 presentation-message fixtures and arbitrary-input checks.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::presentation::{
    CmsgCompleteCinematic, CmsgNextCinematicCamera, CmsgOpeningCinematic, PresentationError,
    SmsgPlayMusic, SmsgPlaySound, SmsgTriggerCinematic,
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

fn assert_fixed_four_byte_boundaries<T>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, PresentationError>,
) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(PresentationError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn trigger_cinematic_literal_is_one_raw_u32() {
    let bytes = fixture(include_str!("fixtures/spec_057/cinematic-sequence.hex"));
    let expected = SmsgTriggerCinematic {
        sequence_id: 0x1122_3344,
    };

    assert_eq!(SmsgTriggerCinematic::OPCODE, 0x00FA);
    assert_eq!(SmsgTriggerCinematic::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), 4);
    assert_eq!(expected.encode_body().unwrap(), bytes);

    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            SmsgTriggerCinematic::decode_body(prefix),
            Err(PresentationError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgTriggerCinematic::decode_body(&trailing),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn standalone_music_and_sound_preserve_raw_u32_ids() {
    for (label, text, sound_id) in [
        (
            "music-zero",
            include_str!("fixtures/spec_057/play-music-zero.hex"),
            0,
        ),
        (
            "music-raw",
            include_str!("fixtures/spec_057/play-music-raw.hex"),
            0x1234_5678,
        ),
        (
            "music-max",
            include_str!("fixtures/spec_057/play-music-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPlayMusic::new(sound_id);
        let decoded = SmsgPlayMusic::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPlayMusic::OPCODE, 0x0277, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.sound_id(), sound_id, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgPlayMusic::decode_body);
    }
    for (label, text, sound_id) in [
        (
            "sound-zero",
            include_str!("fixtures/spec_057/play-sound-zero.hex"),
            0,
        ),
        (
            "sound-raw",
            include_str!("fixtures/spec_057/play-sound-raw.hex"),
            0x1234_5678,
        ),
        (
            "sound-max",
            include_str!("fixtures/spec_057/play-sound-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPlaySound::new(sound_id);
        let decoded = SmsgPlaySound::decode_body(&bytes).unwrap();
        assert_eq!(SmsgPlaySound::OPCODE, 0x02D2, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.sound_id(), sound_id, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgPlaySound::decode_body);
    }
}

#[test]
fn cinematic_client_requests_are_distinct_empty_bodies() {
    let bytes = fixture(include_str!("fixtures/spec_057/cinematic-empty.hex"));
    let opening = CmsgOpeningCinematic;
    let next = CmsgNextCinematicCamera;
    let complete = CmsgCompleteCinematic;

    assert_eq!(CmsgOpeningCinematic::OPCODE, 0x00F9);
    assert_eq!(CmsgNextCinematicCamera::OPCODE, 0x00FB);
    assert_eq!(CmsgCompleteCinematic::OPCODE, 0x00FC);
    assert_eq!(CmsgOpeningCinematic::decode_body(&bytes).unwrap(), opening);
    assert_eq!(CmsgNextCinematicCamera::decode_body(&bytes).unwrap(), next);
    assert_eq!(
        CmsgCompleteCinematic::decode_body(&bytes).unwrap(),
        complete
    );
    assert_eq!(opening.encoded_body_len(), 0);
    assert_eq!(opening.encode_body(), bytes);
    assert_eq!(next.encoded_body_len(), 0);
    assert_eq!(complete.encoded_body_len(), 0);
    assert_eq!(next.encode_body(), bytes);
    assert_eq!(complete.encode_body(), bytes);

    assert!(matches!(
        CmsgOpeningCinematic::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        CmsgNextCinematicCamera::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        CmsgCompleteCinematic::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_cinematic_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..16)) {
        if let Ok(message) = SmsgPlayMusic::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgPlaySound::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgTriggerCinematic::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgOpeningCinematic::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().is_empty());
        }
        if let Ok(message) = CmsgNextCinematicCamera::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().is_empty());
        }
        if let Ok(message) = CmsgCompleteCinematic::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().is_empty());
        }
    }
}
