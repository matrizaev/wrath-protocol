//! Public envelope and bounded-zlib acceptance tests for SPEC-013.

use proptest::prelude::*;
use wrath_protocol::compression::{
    CompressionError, ZlibCompressionLevel, compress_zlib, decompress_zlib,
};
use wrath_protocol::world::envelope::{
    CompressedMoves, CompressedUpdateObject, EnvelopeError, MiniMoveMessage, MultipleMoves,
};
use wrath_protocol::world::opcode::ServerOpcode;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in protocol fixtures contain valid hexadecimal octets"
)]
fn parse_hex_fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "compressed envelope fixtures all contain the four-byte size prefix"
)]
fn compressed_region(body: &[u8]) -> &[u8] {
    body.get(4..).unwrap()
}

#[test]
fn compressed_update_empty_single_and_multiple_object_bodies_match_independent_bytes() {
    let cases = [
        (
            include_str!("fixtures/spec_013/compressed-update-empty.hex"),
            include_str!("fixtures/spec_013/update-empty.hex"),
            "P013-CU-EMPTY",
        ),
        (
            include_str!("fixtures/spec_013/compressed-update-one-out-of-range.hex"),
            include_str!("fixtures/spec_013/update-one-out-of-range.hex"),
            "P013-CU-ONE-OUT-OF-RANGE",
        ),
        (
            include_str!("fixtures/spec_013/compressed-update-two-out-of-range.hex"),
            include_str!("fixtures/spec_013/update-two-out-of-range.hex"),
            "P013-CU-TWO-OUT-OF-RANGE",
        ),
    ];

    for (encoded_text, expected_body_text, fixture_id) in cases {
        let encoded = parse_hex_fixture(encoded_text);
        let expected_body = parse_hex_fixture(expected_body_text);
        let decoded = CompressedUpdateObject::decode_body(&encoded, 64).unwrap();
        assert_eq!(decoded.update_body(), expected_body, "{fixture_id} read");
        assert_eq!(
            decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
            encoded,
            "{fixture_id} write"
        );
        for length in 0..encoded.len() {
            let prefix = encoded.get(..length).unwrap();
            assert!(
                CompressedUpdateObject::decode_body(prefix, 64).is_err(),
                "{fixture_id} prefix length {length}"
            );
        }
    }
}

#[test]
fn multiple_moves_exact_lengths_and_packed_guid_boundaries_match_literal_fixture() {
    let fixture = parse_hex_fixture(include_str!(
        "fixtures/spec_013/multiple-moves-packed-guid-boundaries.hex"
    ));
    let decoded = MultipleMoves::decode_body(&fixture).unwrap();
    assert_eq!(decoded.moves().len(), 2);

    let first = decoded.moves().first().unwrap();
    assert_eq!(first.opcode().value(), 0x00E8);
    assert_eq!(first.wire_length(), 8);
    assert_eq!(first.body(), [0x01, 0x34, 0x04, 0x03, 0x02, 0x01]);

    let second = decoded.moves().get(1).unwrap();
    assert_eq!(second.opcode().value(), 0x00F2);
    assert_eq!(second.wire_length(), 15);
    assert_eq!(
        second.body(),
        [
            0xFF, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0xD4, 0xC3, 0xB2, 0xA1,
        ]
    );
    assert_eq!(decoded.encode_body().unwrap(), fixture);

    let constructed = MultipleMoves::new(vec![
        MiniMoveMessage::new(
            ServerOpcode::new(0x00E8),
            vec![0x01, 0x34, 0x04, 0x03, 0x02, 0x01],
        )
        .unwrap(),
        MiniMoveMessage::new(
            ServerOpcode::new(0x00F2),
            vec![
                0xFF, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0xD4, 0xC3, 0xB2, 0xA1,
            ],
        )
        .unwrap(),
    ])
    .unwrap();
    assert_eq!(constructed.encode_body().unwrap(), fixture);

    let empty = parse_hex_fixture(include_str!("fixtures/spec_013/multiple-moves-empty.hex"));
    assert_eq!(
        MultipleMoves::decode_body(&empty)
            .unwrap()
            .encode_body()
            .unwrap(),
        empty
    );
    for length in 0..fixture.len() {
        let prefix = fixture.get(..length).unwrap();
        assert!(
            MultipleMoves::decode_body(prefix).is_err(),
            "prefix length {length}"
        );
    }
}

#[test]
fn compressed_moves_inflate_directly_to_mini_records_without_inner_u32() {
    let compressed = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-moves-packed-guid-boundaries.hex"
    ));
    let multiple = parse_hex_fixture(include_str!(
        "fixtures/spec_013/multiple-moves-packed-guid-boundaries.hex"
    ));
    let decoded = CompressedMoves::decode_body(&compressed, 25).unwrap();
    let uncompressed = MultipleMoves::decode_body(&multiple).unwrap();
    assert_eq!(decoded.moves(), uncompressed.moves());
    assert_eq!(
        decoded.encode_body(ZlibCompressionLevel::None).unwrap(),
        compressed
    );

    let empty = parse_hex_fixture(include_str!("fixtures/spec_013/compressed-moves-empty.hex"));
    assert_eq!(CompressedMoves::decode_body(&empty, 0).unwrap().moves(), []);
    assert_eq!(
        CompressedMoves::decode_body(&empty, 0)
            .unwrap()
            .encode_body(ZlibCompressionLevel::None)
            .unwrap(),
        empty
    );

    let unknown_opcode = CompressedMoves::new(vec![
        MiniMoveMessage::new(ServerOpcode::new(0xFFFF), vec![0xA5]).unwrap(),
    ])
    .unwrap();
    let encoded = unknown_opcode
        .encode_body(ZlibCompressionLevel::None)
        .unwrap();
    let decoded_unknown = CompressedMoves::decode_body(&encoded, 4).unwrap();
    assert_eq!(
        decoded_unknown.moves().first().unwrap().opcode().value(),
        0xFFFF
    );
    assert_eq!(decoded_unknown.moves().first().unwrap().body(), [0xA5]);

    for length in 0..compressed.len() {
        let prefix = compressed.get(..length).unwrap();
        assert!(
            CompressedMoves::decode_body(prefix, 64).is_err(),
            "compressed-moves prefix length {length}"
        );
    }
}

#[test]
fn zlib_stream_rules_reject_truncation_bad_checksum_trailing_and_concatenation() {
    let truncated = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-truncated.hex"
    ));
    let bad_checksum = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-bad-checksum.hex"
    ));
    let trailing = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-trailing-byte.hex"
    ));
    let concatenated = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-concatenated.hex"
    ));

    assert!(matches!(
        CompressedUpdateObject::decode_body(&truncated, 64),
        Err(EnvelopeError::Compression(
            CompressionError::IncompleteStream
        ))
    ));
    assert!(matches!(
        CompressedUpdateObject::decode_body(&bad_checksum, 64),
        Err(EnvelopeError::Compression(
            CompressionError::Decompression { .. }
        ))
    ));
    for (fixture, fixture_id) in [
        (trailing, "P013-CU-TRAILING"),
        (concatenated, "P013-CU-CONCATENATED"),
    ] {
        assert!(
            matches!(
                CompressedUpdateObject::decode_body(&fixture, 64),
                Err(EnvelopeError::Compression(
                    CompressionError::TrailingInput { .. }
                ))
            ),
            "{fixture_id}"
        );
    }
}

#[test]
fn declared_lengths_and_caller_expansion_limits_remain_distinct() {
    let exact = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-empty.hex"
    ));
    let compressed = compressed_region(&exact);
    assert_eq!(decompress_zlib(compressed, 4).unwrap(), [0, 0, 0, 0]);
    assert!(matches!(
        decompress_zlib(compressed, 3),
        Err(CompressionError::OutputLimitExceeded { limit: 3 })
    ));
    assert!(matches!(
        CompressedUpdateObject::decode_body(&exact, 3),
        Err(EnvelopeError::Compression(
            CompressionError::OutputLimitExceeded { limit: 3 }
        ))
    ));

    let declared_long = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-declared-long.hex"
    ));
    assert!(matches!(
        CompressedUpdateObject::decode_body(&declared_long, 64),
        Err(EnvelopeError::InflatedLengthMismatch {
            declared: 5,
            actual: 4
        })
    ));
    let declared_short = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-update-declared-short.hex"
    ));
    assert!(matches!(
        CompressedUpdateObject::decode_body(&declared_short, 64),
        Err(EnvelopeError::InflatedLengthMismatch {
            declared: 3,
            actual: 4
        })
    ));

    let short_moves = parse_hex_fixture(include_str!(
        "fixtures/spec_013/compressed-moves-declared-short.hex"
    ));
    assert!(matches!(
        CompressedMoves::decode_body(&short_moves, 64),
        Err(EnvelopeError::InflatedLengthMismatch {
            declared: 24,
            actual: 25
        })
    ));
}

#[test]
fn nested_boundaries_and_mini_length_limits_are_checked() {
    let region_short = parse_hex_fixture(include_str!(
        "fixtures/spec_013/multiple-moves-region-short.hex"
    ));
    assert!(matches!(
        MultipleMoves::decode_body(&region_short),
        Err(EnvelopeError::RegionLengthMismatch {
            declared: 24,
            available: 25
        })
    ));

    let record_short = parse_hex_fixture(include_str!(
        "fixtures/spec_013/multiple-moves-record-short.hex"
    ));
    assert!(matches!(
        MultipleMoves::decode_body(&record_short),
        Err(EnvelopeError::MiniMoveLengthTooShort { length: 0 })
    ));

    let child_truncated = parse_hex_fixture(include_str!(
        "fixtures/spec_013/multiple-moves-child-truncated.hex"
    ));
    assert!(matches!(
        MultipleMoves::decode_body(&child_truncated),
        Err(EnvelopeError::Read(_))
    ));

    let maximum = MiniMoveMessage::new(ServerOpcode::new(0xFFFF), vec![0; 253]).unwrap();
    assert_eq!(maximum.wire_length(), u8::MAX);
    assert!(matches!(
        MiniMoveMessage::new(ServerOpcode::new(0xFFFF), vec![0; 254]),
        Err(EnvelopeError::MiniMoveTooLong {
            body_length: 254,
            maximum: 253
        })
    ));
}

#[test]
fn zlib_streaming_crosses_scratch_chunks_and_enforces_limit_during_expansion() {
    let input = vec![0x5A; 100_000];
    let compressed = compress_zlib(&input, ZlibCompressionLevel::Default).unwrap();
    assert_eq!(decompress_zlib(&compressed, input.len()).unwrap(), input);
    assert!(matches!(
        decompress_zlib(&compressed, 99_999),
        Err(CompressionError::OutputLimitExceeded { limit: 99_999 })
    ));
}

#[test]
fn compressed_update_roundtrips_with_caller_selected_default_level() {
    let body = parse_hex_fixture(include_str!(
        "fixtures/spec_013/update-one-out-of-range.hex"
    ));
    let value = CompressedUpdateObject::new(body.clone()).unwrap();
    let encoded = value.encode_body(ZlibCompressionLevel::Default).unwrap();
    assert_eq!(
        CompressedUpdateObject::decode_body(&encoded, body.len())
            .unwrap()
            .update_body(),
        body
    );
}

proptest! {
    #[test]
    fn zlib_compress_decompress_roundtrip(input in prop::collection::vec(any::<u8>(), 0..512)) {
        let compressed = compress_zlib(&input, ZlibCompressionLevel::None).unwrap();
        prop_assert_eq!(decompress_zlib(&compressed, input.len()).unwrap(), input);
    }

    #[test]
    fn arbitrary_zlib_and_envelope_inputs_do_not_panic(
        bytes in prop::collection::vec(any::<u8>(), 0..256),
        output_limit in 0_usize..512,
    ) {
        drop(decompress_zlib(&bytes, output_limit));
        let decoded = MultipleMoves::decode_body(&bytes);
        if let Ok(value) = decoded {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(MultipleMoves::decode_body(&encoded).unwrap(), value);
        }
        drop(CompressedMoves::decode_body(&bytes, output_limit));
        drop(CompressedUpdateObject::decode_body(&bytes, output_limit));
    }
}
