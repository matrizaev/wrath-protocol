//! Public byte-level acceptance tests for SPEC-006 login transfer packets.

use proptest::prelude::any;
use proptest::test_runner::TestCaseError;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::{
    CmsgTransferAccept, CmsgTransferCancel, CmsgTransferResume, SmsgTransferData,
    SmsgTransferInitiate, TransferError,
};

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn assert_every_prefix_fails(packet: &[u8], decode_fails: impl Fn(&[u8]) -> bool) {
    for prefix_length in 0..packet.len() {
        let prefix = packet.get(..prefix_length);
        assert!(
            prefix.is_some_and(&decode_fails),
            "prefix {prefix_length} unexpectedly decoded"
        );
    }
}

fn assert_trailing_rejected(packet: &[u8], decode_fails: impl Fn(&[u8]) -> bool) {
    let mut trailing = packet.to_vec();
    trailing.push(0);
    assert!(decode_fails(&trailing));
}

#[test]
fn server_transfer_initiate_literals_preserve_raw_fields_and_exact_lengths()
-> Result<(), Box<dyn std::error::Error>> {
    let empty_bytes = fixture(include_str!("fixtures/spec_006/init-empty.hex"))?;
    let empty_expected = SmsgTransferInitiate::try_new(
        Vec::new(),
        0,
        [
            0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d,
            0x2e, 0x2f,
        ],
    )?;
    let empty_decoded = SmsgTransferInitiate::decode_packet(&empty_bytes)?;
    assert_eq!(empty_decoded, empty_expected);
    assert_eq!(empty_decoded.filename(), b"");
    assert_eq!(empty_decoded.filename_length(), 0);
    assert_eq!(empty_decoded.file_size(), 0);
    assert_eq!(empty_decoded.digest(), empty_expected.digest());
    assert_eq!(empty_decoded.opcode(), 0x30);
    assert_eq!(empty_decoded.encoded_packet_len(), 26);
    assert_eq!(empty_expected.encode_packet()?, empty_bytes);
    assert_every_prefix_fails(&empty_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&empty_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });

    let binary_bytes = fixture(include_str!("fixtures/spec_006/init-binary.hex"))?;
    let binary_expected = SmsgTransferInitiate::try_new(
        vec![0x41, 0x00, 0xff],
        0x0102_0304_0506_0708,
        empty_expected.digest().to_owned(),
    )?;
    let binary_decoded = SmsgTransferInitiate::decode_packet(&binary_bytes)?;
    assert_eq!(binary_decoded, binary_expected);
    assert_eq!(binary_decoded.filename(), &[0x41, 0x00, 0xff]);
    assert_eq!(binary_decoded.filename_length(), 3);
    assert_eq!(binary_decoded.file_size(), 0x0102_0304_0506_0708);
    assert_eq!(binary_decoded.encoded_packet_len(), 29);
    assert_eq!(binary_expected.encode_packet()?, binary_bytes);
    assert_every_prefix_fails(&binary_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&binary_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });

    let maximum_bytes = fixture(include_str!("fixtures/spec_006/init-max.hex"))?;
    let maximum_expected =
        SmsgTransferInitiate::try_new(vec![0x41; 254], u64::MAX, *empty_expected.digest())?;
    let maximum_decoded = SmsgTransferInitiate::decode_packet(&maximum_bytes)?;
    assert_eq!(maximum_decoded, maximum_expected);
    assert_eq!(maximum_decoded.filename().len(), 254);
    assert_eq!(maximum_decoded.filename_length(), 254);
    assert_eq!(maximum_decoded.file_size(), u64::MAX);
    assert_eq!(maximum_decoded.encoded_packet_len(), 280);
    assert_eq!(maximum_expected.encode_packet()?, maximum_bytes);
    assert_every_prefix_fails(&maximum_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&maximum_bytes, |input| {
        SmsgTransferInitiate::decode_packet(input).is_err()
    });
    Ok(())
}

#[test]
fn transfer_initiate_rejects_native_clamp_boundary_without_truncation()
-> Result<(), Box<dyn std::error::Error>> {
    let overlong = fixture(include_str!("fixtures/spec_006/init-overlong.hex"))?;
    assert!(matches!(
        SmsgTransferInitiate::decode_packet(&overlong),
        Err(TransferError::FilenameTooLong {
            actual: 255,
            maximum: 254,
        })
    ));
    assert!(matches!(
        SmsgTransferInitiate::try_new(vec![0x41; 255], 0, [0; 16]),
        Err(TransferError::FilenameTooLong {
            actual: 255,
            maximum: 254,
        })
    ));
    assert!(matches!(
        SmsgTransferInitiate::try_new(vec![0x41; 256], 0, [0; 16]),
        Err(TransferError::FilenameTooLong {
            actual: 256,
            maximum: 254,
        })
    ));
    for count in u8::MIN..=u8::MAX {
        let mut packet = Vec::new();
        packet.push(0x30);
        packet.push(count);
        packet.extend(std::iter::repeat_n(0x41, usize::from(count)));
        packet.extend(0u64.to_le_bytes());
        packet.extend([0; 16]);
        let decoded = SmsgTransferInitiate::decode_packet(&packet);
        if count == u8::MAX {
            assert!(matches!(
                decoded,
                Err(TransferError::FilenameTooLong {
                    actual: 255,
                    maximum: 254,
                })
            ));
        } else {
            let decoded = decoded?;
            assert_eq!(decoded.filename_length(), count);
            assert_eq!(decoded.encoded_packet_len(), 26 + usize::from(count));
            assert_eq!(decoded.encode_packet()?, packet);
        }
    }
    Ok(())
}

#[test]
fn server_transfer_data_literals_cover_empty_binary_and_u16_maximum()
-> Result<(), Box<dyn std::error::Error>> {
    let empty_bytes = fixture(include_str!("fixtures/spec_006/data-empty.hex"))?;
    let empty_expected = SmsgTransferData::try_new(Vec::new())?;
    let empty_decoded = SmsgTransferData::decode_packet(&empty_bytes)?;
    assert_eq!(empty_decoded, empty_expected);
    assert_eq!(empty_decoded.data(), b"");
    assert_eq!(empty_decoded.data_length(), 0);
    assert_eq!(empty_decoded.opcode(), 0x31);
    assert_eq!(empty_decoded.encoded_packet_len(), 3);
    assert_eq!(empty_expected.encode_packet()?, empty_bytes);
    assert_every_prefix_fails(&empty_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&empty_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });

    let binary_bytes = fixture(include_str!("fixtures/spec_006/data-binary.hex"))?;
    let binary_expected = SmsgTransferData::try_new(vec![0x00, 0xff, 0x41, 0x00])?;
    let binary_decoded = SmsgTransferData::decode_packet(&binary_bytes)?;
    assert_eq!(binary_decoded, binary_expected);
    assert_eq!(binary_decoded.data(), &[0x00, 0xff, 0x41, 0x00]);
    assert_eq!(binary_decoded.data_length(), 4);
    assert_eq!(binary_decoded.encoded_packet_len(), 7);
    assert_eq!(binary_expected.encode_packet()?, binary_bytes);
    assert_every_prefix_fails(&binary_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&binary_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });

    let maximum_bytes = fixture(include_str!("fixtures/spec_006/data-max.hex"))?;
    let maximum_expected = SmsgTransferData::try_new(vec![0xa5; 65_535])?;
    let maximum_decoded = SmsgTransferData::decode_packet(&maximum_bytes)?;
    assert_eq!(maximum_decoded, maximum_expected);
    assert_eq!(maximum_decoded.data().len(), 65_535);
    assert_eq!(maximum_decoded.data_length(), u16::MAX);
    assert_eq!(maximum_decoded.encoded_packet_len(), 65_538);
    assert_eq!(maximum_expected.encode_packet()?, maximum_bytes);
    assert_every_prefix_fails(&maximum_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&maximum_bytes, |input| {
        SmsgTransferData::decode_packet(input).is_err()
    });

    assert!(matches!(
        SmsgTransferData::try_new(vec![0; 65_536]),
        Err(TransferError::ChunkTooLong {
            actual: 65_536,
            maximum: 65_535,
        })
    ));
    let short = fixture(include_str!("fixtures/spec_006/data-short.hex"))?;
    assert!(matches!(
        SmsgTransferData::decode_packet(&short),
        Err(TransferError::Read(ReadError::Truncated {
            offset: 3,
            needed: 2,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn client_transfer_accept_and_cancel_are_distinct_opcode_only_packets()
-> Result<(), Box<dyn std::error::Error>> {
    let accept_bytes = fixture(include_str!("fixtures/spec_006/accept.hex"))?;
    let accept = CmsgTransferAccept::new();
    assert_eq!(CmsgTransferAccept::decode_packet(&accept_bytes)?, accept);
    assert_eq!(accept.opcode(), 0x32);
    assert_eq!(accept.encoded_packet_len(), 1);
    assert_eq!(accept.encode_packet()?, accept_bytes);
    assert_every_prefix_fails(&accept_bytes, |input| {
        CmsgTransferAccept::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&accept_bytes, |input| {
        CmsgTransferAccept::decode_packet(input).is_err()
    });

    let cancel_bytes = fixture(include_str!("fixtures/spec_006/cancel.hex"))?;
    let cancel = CmsgTransferCancel::new();
    assert_eq!(CmsgTransferCancel::decode_packet(&cancel_bytes)?, cancel);
    assert_eq!(cancel.opcode(), 0x34);
    assert_eq!(cancel.encoded_packet_len(), 1);
    assert_eq!(cancel.encode_packet()?, cancel_bytes);
    assert_every_prefix_fails(&cancel_bytes, |input| {
        CmsgTransferCancel::decode_packet(input).is_err()
    });
    assert_trailing_rejected(&cancel_bytes, |input| {
        CmsgTransferCancel::decode_packet(input).is_err()
    });

    let accept_trailing = fixture(include_str!("fixtures/spec_006/accept-trailing.hex"))?;
    let cancel_trailing = fixture(include_str!("fixtures/spec_006/cancel-trailing.hex"))?;
    assert!(matches!(
        CmsgTransferAccept::decode_packet(&accept_trailing),
        Err(TransferError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1,
        }))
    ));
    assert!(matches!(
        CmsgTransferCancel::decode_packet(&cancel_trailing),
        Err(TransferError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn client_transfer_resume_preserves_zero_asymmetric_and_maximum_offsets()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "L006-RESUME-ZERO",
            include_str!("fixtures/spec_006/resume-zero.hex"),
            0,
        ),
        (
            "L006-RESUME",
            include_str!("fixtures/spec_006/resume.hex"),
            0x0102_0304_0506_0708,
        ),
        (
            "L006-RESUME-MAX",
            include_str!("fixtures/spec_006/resume-max.hex"),
            u64::MAX,
        ),
    ];
    for (label, text, offset) in cases {
        let bytes = fixture(text)?;
        let expected = CmsgTransferResume::new(offset);
        let decoded = CmsgTransferResume::decode_packet(&bytes)?;
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.offset(), offset, "{label}");
        assert_eq!(decoded.opcode(), 0x33, "{label}");
        assert_eq!(decoded.encoded_packet_len(), 9, "{label}");
        assert_eq!(expected.encode_packet()?, bytes, "{label}");
        assert_every_prefix_fails(&bytes, |input| {
            CmsgTransferResume::decode_packet(input).is_err()
        });
        assert_trailing_rejected(&bytes, |input| {
            CmsgTransferResume::decode_packet(input).is_err()
        });
    }
    Ok(())
}

#[test]
fn transfer_decoders_reject_wrong_opcodes_and_preserve_directional_shapes() {
    assert!(matches!(
        SmsgTransferInitiate::decode_packet(&[0x31]),
        Err(TransferError::UnexpectedOpcode { actual: 0x31 })
    ));
    assert!(matches!(
        SmsgTransferData::decode_packet(&[0x30]),
        Err(TransferError::UnexpectedOpcode { actual: 0x30 })
    ));
    assert!(matches!(
        CmsgTransferAccept::decode_packet(&[0x34]),
        Err(TransferError::UnexpectedOpcode { actual: 0x34 })
    ));
    assert!(matches!(
        CmsgTransferResume::decode_packet(&[0x32]),
        Err(TransferError::UnexpectedOpcode { actual: 0x32 })
    ));
    assert!(matches!(
        CmsgTransferCancel::decode_packet(&[0x33]),
        Err(TransferError::UnexpectedOpcode { actual: 0x33 })
    ));
}

proptest! {
    #[test]
    fn transfer_arbitrary_packets_never_panic(input in proptest::collection::vec(any::<u8>(), 0..66_000)) {
        if let Ok(decoded) = SmsgTransferInitiate::decode_packet(&input) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        if let Ok(decoded) = SmsgTransferData::decode_packet(&input) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        if let Ok(decoded) = CmsgTransferAccept::decode_packet(&input) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        if let Ok(decoded) = CmsgTransferResume::decode_packet(&input) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        if let Ok(decoded) = CmsgTransferCancel::decode_packet(&input) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
    }

    #[test]
    fn transfer_structured_u8_and_u16_count_mutations_are_bounded(
        filename_count in any::<u8>(),
        filename in proptest::collection::vec(any::<u8>(), 0..256),
        file_size in any::<u64>(),
        chunk_count in any::<u16>(),
        chunk in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let mut initiate = Vec::new();
        initiate.push(0x30);
        initiate.push(filename_count);
        initiate.extend_from_slice(&filename);
        initiate.extend_from_slice(&file_size.to_le_bytes());
        initiate.extend_from_slice(&[0x5a; 16]);
        if let Ok(decoded) = SmsgTransferInitiate::decode_packet(&initiate) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), initiate.as_slice());
        }

        let mut data = Vec::new();
        data.push(0x31);
        data.extend_from_slice(&chunk_count.to_le_bytes());
        data.extend_from_slice(&chunk);
        if let Ok(decoded) = SmsgTransferData::decode_packet(&data) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), data.as_slice());
        }
    }
}
